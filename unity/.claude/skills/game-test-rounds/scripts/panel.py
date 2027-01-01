#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Instala no projeto Unity o painel de anotações: F8 com o jogo rodando cria a ficha da correção.

  uv run panel.py install --root .     copia para Packages/com.sawcunha.playtest-notes, ou atualiza
  uv run panel.py check --root .       diz se está instalado e em qual versão
  uv run panel.py remove --root .

Só mexe na pasta do pacote. Usa só a biblioteca padrão.
"""
import argparse
import json
import pathlib
import shutil
import sys

NOME = "com.sawcunha.playtest-notes"
ORIGEM = pathlib.Path(__file__).resolve().parent.parent / "assets" / "unity" / NOME


def dados(pasta):
    """(versão, None) se a pasta é deste pacote, (None, motivo) se não é."""
    try:
        d = json.loads((pasta / "package.json").read_text(encoding="utf-8-sig"))
        return (d["version"], None) if d.get("name") == NOME else (None, "é de outro pacote")
    except (OSError, ValueError, KeyError) as e:
        return None, f"não tem um package.json que eu reconheça ({type(e).__name__})"


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("acao", choices=["install", "check", "remove"])
    p.add_argument("--root", dest="raiz", default=".")
    a = p.parse_args()
    raiz = pathlib.Path(a.raiz).resolve()
    # O jogo pode estar em uma pasta dentro do repositório, como jogo/
    if not (raiz / "ProjectSettings/ProjectVersion.txt").exists() and not list(raiz.glob("*.uproject")):
        dentro = [x for x in raiz.glob("*/") if (x / "ProjectSettings/ProjectVersion.txt").exists() or list(x.glob("*.uproject"))]
        raiz = dentro[0] if len(dentro) == 1 else raiz
    if not (raiz / "ProjectSettings" / "ProjectVersion.txt").is_file():
        sys.exit(f"Erro: {raiz} não é um projeto da Unity. Passe a pasta em --root.")
    alvo = raiz / "Packages" / NOME
    versao, motivo = dados(alvo) if alvo.exists() else (None, None)
    if motivo:
        sys.exit(f"Erro: {alvo} {motivo}. Não mexi nela.")
    nova, _ = dados(ORIGEM)
    if a.acao == "check":
        print(f"Instalado: {versao}" + ("" if versao == nova else f". Há a {nova}: rode install") if versao else "Não instalado")
        return
    if a.acao == "remove":
        if versao:
            shutil.rmtree(alvo)
        print("Removido. As anotações já feitas continuam em docs/." if versao else "Não estava instalado")
        return
    # Troca arquivo por arquivo: os .meta que a Unity criou ficam, e com eles as referências
    novos = {f.relative_to(ORIGEM) for f in ORIGEM.rglob("*") if f.is_file()}
    for f in [f for f in alvo.rglob("*") if f.is_file()] if versao else []:
        r = f.relative_to(alvo)
        if (r.with_suffix("") if r.suffix == ".meta" else r) not in novos and not (alvo / r.with_suffix("")).is_dir():
            f.unlink()
    for r in sorted(novos):
        (alvo / r).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ORIGEM / r, alvo / r)
    print(f"Painel {nova} em {alvo.relative_to(raiz)}. Volte para a Unity, espere compilar, dê Play e aperte F8.")
    if not (raiz / "docs" / "STATUS.md").is_file():
        print("Falta docs/STATUS.md: sem ele as anotações ficam guardadas, mas não viram ficha (game-maestro ou game-adopt).")


if __name__ == "__main__":
    main()
