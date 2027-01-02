// Lembretes, proteção de arquivos e hooks no OpenCode. O instalador põe em .opencode/plugins/ e quem decide é o hooks.py.
// Desligar uma parte: [hooks] em .skills-jogo/config.toml. Tudo: instalador com --sem-hooks e --sem-rules.
import { spawn } from "node:child_process"
import { existsSync, readdirSync, readFileSync } from "node:fs"
import path from "node:path"
import { fileURLToPath } from "node:url"

const RAIZ = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..")
const SCRIPT = path.join(RAIZ, ".agents/skills/game-maestro/scripts/hooks.py")

/** Chama o hooks.py. Se ele falhar ou demorar, o trabalho segue. */
function hook(quando, dados, tempo) {
  return new Promise((pronto) => {
    if (!existsSync(SCRIPT)) return pronto(null)
    let saida = ""
    const p = spawn("uv", ["run", "--quiet", "--no-project", "--script", SCRIPT, quando, "--tool", "opencode"], { cwd: RAIZ, stdio: ["pipe", "pipe", "ignore"], windowsHide: true })
    const fim = setTimeout(() => p.kill(), tempo)
    p.on("error", () => { clearTimeout(fim); pronto(null) })
    p.stdin.on("error", () => {})
    p.stdout.on("data", (x) => (saida += x))
    p.on("close", () => {
      clearTimeout(fim)
      try { pronto(JSON.parse(saida)) } catch { pronto(null) }
    })
    p.stdin.end(JSON.stringify(dados))
  })
}

/** "**\/Assets/**\/*.cs" vira expressão regular. */
function padrao(g) {
  const r = g.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*\*\//g, "\0").replace(/\*\*/g, "\x01").replace(/\*/g, "[^/]*").replace(/\0/g, "(?:.*/)?").replace(/\x01/g, ".*")
  return new RegExp(`^${r}$`)
}

function lembretes() {
  const pasta = path.join(RAIZ, ".opencode/rules")
  if (!existsSync(pasta)) return []
  return readdirSync(pasta).filter((f) => /^game-.*\.md$/.test(f)).map((f) => {
    const [, topo, ...corpo] = readFileSync(path.join(pasta, f), "utf8").replace(/\r\n/g, "\n").split("---\n")
    return { nome: f, globs: topo.match(/^globs: (.*)$/m)[1].split(", ").map(padrao), texto: corpo.join("---\n").trim() }
  })
}

export const GameSkills = async ({ client }) => {
  const regras = lembretes()
  const conversas = new Map()
  const conversa = (id) => {
    if (!conversas.has(id)) conversas.set(id, { lidos: new Set(), pedidos: new Map(), falas: 0, situacao: undefined, filha: undefined, nossa: false })
    return conversas.get(id)
  }
  const filha = async (id) => {
    const c = conversa(id)
    if (c.filha === undefined) c.filha = !!(await client.session.get({ path: { id } }).catch(() => null))?.data?.parentID
    return c.filha
  }
  const arquivos = (ferramenta, args = {}) => {
    if (args.patchText) return [...args.patchText.matchAll(/^\*\*\* (?:Add|Update|Delete) File: (.+)$|^\*\*\* Move to: (.+)$/gm)].map((m) => (m[1] ?? m[2]).trim())
    const f = args.filePath ?? args.path
    return ["read", "write", "edit", "multiedit"].includes(ferramenta) && f ? [f] : []
  }

  return {
    "chat.message": async ({ sessionID }) => {
      const c = conversa(sessionID)
      c.falas++
    },
    "experimental.chat.system.transform": async ({ sessionID }, saida) => {
      if (!sessionID || (await filha(sessionID))) return
      const c = conversa(sessionID)
      // Uma vez por conversa: mudar o começo dela a cada volta jogaria fora o cache do modelo
      if (c.situacao === undefined) c.situacao = (await hook("start", {}, 20000))?.text ?? ""
      if (c.situacao) saida.system.push(c.situacao)
    },
    "tool.execute.before": async ({ tool, sessionID }, { args }) => {
      if (tool === "task") return void (await hook("guard", { agent: args.subagent_type }, 10000))
      const mexe = tool === "read" ? [] : arquivos(tool, args)
      const ia = /meshmind_+neural_/.test(tool)
      if (tool !== "bash" && !mexe.length && !ia) return
      const r = await hook("guard", { command: tool === "bash" ? args.command : "", files: mexe, sub: await filha(sessionID), tool, args: ia ? args : {} }, 10000)
      if (!r) return
      const c = conversa(sessionID)
      if (r.decision === "deny") throw new Error(r.reason)
      // Um plugin não abre a pergunta do OpenCode. Barra, e só libera depois que a pessoa falar de novo
      const chave = tool === "bash" ? args.command : ia ? tool + JSON.stringify(args) : mexe.join("|")
      if (c.pedidos.has(chave) && c.falas > c.pedidos.get(chave)) return void c.pedidos.delete(chave)
      c.pedidos.set(chave, c.falas)
      throw new Error(`${r.reason} Not done. Ask the user in the chat, and wait for the answer. If they say yes, repeat exactly this call.`)
    },
    "tool.execute.after": async ({ tool, sessionID, args }, saida) => {
      const c = conversa(sessionID)
      for (const f of arquivos(tool, args)) {
        const r = path.relative(RAIZ, path.resolve(RAIZ, f)).replaceAll("\\", "/")
        for (const x of regras) {
          if (c.lidos.has(x.nome) || !x.globs.some((g) => g.test(r))) continue
          c.lidos.add(x.nome)
          saida.output += `\n\n<project-rule for="${r}">\n${x.texto}\n</project-rule>`
        }
      }
    },
    event: async ({ event }) => {
      const id = event.properties?.sessionID
      if (event.type === "session.compacted") {
        const c = conversa(id)
        c.lidos.clear()
        c.situacao = undefined
      }
      if (event.type !== "session.idle" || (await filha(id))) return
      const c = conversa(id)
      const r = await hook("finish", { stop_hook_active: c.nossa }, 60000)
      c.nossa = false
      if (!r?.text) return
      c.nossa = true
      c.falas-- // esta mensagem é nossa, e não vale como um sim da pessoa
      await client.session.prompt({ path: { id }, body: { parts: [{ type: "text", text: r.text }] } }).catch(() => {})
    },
  }
}
