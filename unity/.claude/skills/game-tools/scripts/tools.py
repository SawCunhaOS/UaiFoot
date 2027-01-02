#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Mostra o que está pronto e o que falta para desenvolver o jogo. Só lê, não instala nada.

  uv run tools.py --root GAME_FOLDER
"""
import argparse
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys

PACOTES = {
    "com.unity.pipeline": "o Claude agir no editor",
    "com.unity.probuilder": "blockout",
    "com.unity.cinemachine": "câmera",
    "com.unity.timeline": "cutscenes",
    "com.unity.terrain-tools": "terreno",
    "com.unity.behavior": "comportamento de inimigos",
    "com.unity.visualscripting": "protótipo sem código",
    "com.unity.formats.fbx": "enviar blockout para a arte",
    "com.unity.ai.navigation": "navegação",
    "com.unity.inputsystem": "entrada",
}
PLUGINS = {
    "ModelContextProtocol": "o Claude agir no editor",
    "AllToolsets": "as ferramentas do MCP",
    "PCG": "conteúdo por regra",
    "ModelingToolsEditorMode": "blockout",
    "MovieRenderPipeline": "gerar vídeo",
}


def versao(cmd):
    if not shutil.which(cmd[0]):
        return None
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=20)
        saida = (r.stdout or r.stderr).strip().splitlines()
        return saida[0][:60] if r.returncode == 0 and saida else None
    except (OSError, subprocess.TimeoutExpired):
        return None


def linha(ok, nome, para, como=""):
    print(f"  [{'ok' if ok else 'falta'}] {nome}: {ok if isinstance(ok, str) else para}" + (f"\n         {como}" if not ok and como else ""))


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--root", dest="raiz", default=".")
    raiz = pathlib.Path(p.parse_args().raiz)
    # O jogo pode estar em uma pasta dentro do repositório, como jogo/
    if not (raiz / "ProjectSettings/ProjectVersion.txt").exists() and not list(raiz.glob("*.uproject")):
        dentro = [x for x in raiz.glob("*/") if (x / "ProjectSettings/ProjectVersion.txt").exists() or list(x.glob("*.uproject"))]
        raiz = dentro[0] if len(dentro) == 1 else raiz
    so = platform.system()
    pv = raiz / "ProjectSettings" / "ProjectVersion.txt"
    up = sorted(raiz.glob("*.uproject"))
    engine = "unity" if pv.exists() else "unreal" if up else None

    print(f"Sistema: {so}\n\nBase")
    linha(versao(["uv", "--version"]), "uv", "rodar os scripts", "https://docs.astral.sh/uv/")
    linha(versao(["git", "--version"]), "git", "ponto de volta", "instale pelo gerenciador do sistema")
    linha(versao(["git", "lfs", "version"]), "git-lfs", "arquivos grandes", "instale git-lfs e rode: git lfs install")
    blender = os.environ.get("BLENDER_BIN") or next((x for x in ("blender", "/Applications/Blender.app/Contents/MacOS/Blender", *sorted(map(str, pathlib.Path(os.environ.get("ProgramFiles", "/nada")).glob("Blender Foundation/Blender 5.2/blender.exe")))) if shutil.which(x)), "blender")
    linha(versao([blender, "--version"]), "Blender", "só para criar modelos 3D com o MeshMind: precisa ser o 5.2 LTS", "https://www.blender.org/download/lts/")

    print("\nProjeto")
    if not engine:
        print("  Nenhum projeto Unity ou Unreal nesta pasta. Confira --root.")
    if engine == "unity":
        m = re.search(r"m_EditorVersion:\s*(\S+)", pv.read_text(encoding="utf-8", errors="ignore"))
        print(f"  Unity {m.group(1) if m else 'versão não lida'}")
        linha(versao(["unity", "--version"]), "Unity CLI", "abrir, testar, gerar build e controlar o editor",
              "irm https://unity.com/install.ps1 | iex" if so == "Windows" else "curl -fsSL https://unity.com/install.sh | bash")
        try:
            deps = json.loads((raiz / "Packages" / "manifest.json").read_text(encoding="utf-8")).get("dependencies", {})
        except (OSError, json.JSONDecodeError):
            deps = {}
            print("  Packages/manifest.json não foi lido")
        for nome, para in PACOTES.items():
            linha(deps.get(nome), nome, para, "unity pipeline install" if nome == "com.unity.pipeline" else "")
    if engine == "unreal":
        try:
            dados = json.loads(up[0].read_text(encoding="utf-8-sig"))
        except (OSError, json.JSONDecodeError):
            dados = {}
            print(f"  {up[0].name} não foi lido")
        print(f"  Unreal {dados.get('EngineAssociation') or 'compilada do código-fonte'}")
        ligados = {x.get("Name") for x in dados.get("Plugins", []) if x.get("Enabled")}
        for nome, para in PLUGINS.items():
            linha("ligado" if nome in ligados else None, nome, para + " (pode já vir ligado por padrão)" if nome == "PCG" else para)
        mcp = [c for c in (raiz / ".mcp.json", raiz.resolve().parent / ".mcp.json") if c.exists() and "unreal-mcp" in c.read_text(errors="ignore")]
        linha("achado" if mcp else None, ".mcp.json", "ligar o Claude ao editor", "no console do editor: ModelContextProtocol.GenerateClientConfig ClaudeCode")
    if engine:
        print("\nControle de versão")
        r = raiz.resolve()
        topo = next((x for x in (r, *r.parents) if (x / ".git").exists()), None)
        linha("sim" if topo else None, "repositório git", "sem ele não há volta", "git init")
        linha("sim" if topo and any((x / ".gitignore").exists() for x in (r, topo)) else None, ".gitignore", "deixar pastas geradas de fora")
        attr = next((x / ".gitattributes" for x in (r, topo) if x and (x / ".gitattributes").exists()), None)
        linha("sim" if attr and "filter=lfs" in attr.read_text(errors="ignore") else None, "regras do LFS", "textura, som e modelo", 'git lfs track "*.psd" "*.fbx" "*.wav"')
    print("\nInstale só o que a próxima fase usa.")


if __name__ == "__main__":
    main()
