#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Procura jogos parecidos na Steam, no GitHub e na App Store.

  uv run search_games.py "lose on purpose" "let the king win" [--in steam github apple] [--n 8] [--output file.json]

Só lê páginas públicas. Não dá veredito: lista candidatos para você abrir e comparar.
GITHUB_TOKEN no ambiente aumenta o limite do GitHub. Sai com código 2 se alguma fonte falhou.
"""
import argparse
import datetime
import html
import json
import os
import pathlib
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

HOJE = datetime.date.today()


def pegar(url, params, cab=None):
    req = urllib.request.Request(f"{url}?{urllib.parse.urlencode(params)}", headers={"User-Agent": "gd-idea/1.0", **(cab or {})})
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.load(r)


def steam(termo, n):
    d = pegar("https://store.steampowered.com/api/storesearch/", {"term": termo, "l": "english", "cc": "US"})
    return [{"id": f"steam:{i['id']}", "app": i["id"], "name": i["name"], "link": f"https://store.steampowered.com/app/{i['id']}/"}
            for i in d.get("items", []) if i.get("type", "app") == "app"][:n]


def detalhar_steam(j):
    d = pegar("https://store.steampowered.com/api/appdetails", {"appids": j["app"], "l": "english"}).get(str(j["app"])) or {}
    d = d.get("data") or {}
    if d.get("type") not in (None, "game", "demo"):
        return False
    data = d.get("release_date") or {}
    j["status"] = "status not given" if not d else f"coming soon ({data.get('date') or 'no date'})" if data.get("coming_soon") else f"released {data.get('date', '')}".strip()
    j["summary"] = html.unescape(d.get("short_description", ""))
    n = (d.get("recommendations") or {}).get("total")
    j["interest"] = f"{n} reviews" if n else "few or no reviews"
    return True


def github(termo, n):
    cab = {"Accept": "application/vnd.github+json"}
    if os.environ.get("GITHUB_TOKEN"):
        cab["Authorization"] = "Bearer " + os.environ["GITHUB_TOKEN"]
    d = pegar("https://api.github.com/search/repositories", {"q": f"{termo} game in:name,description,topics", "per_page": n}, cab)
    fora = []
    for i in d.get("items", []):
        dias = (HOJE - datetime.date.fromisoformat(i["pushed_at"][:10])).days
        estado = "archived" if i.get("archived") else "active" if dias <= 183 else "stopped" if dias > 365 else "low activity"
        lic = (i.get("license") or {}).get("spdx_id") or "no license"
        fora.append({"id": f"github:{i['full_name']}", "name": i["full_name"], "link": i["html_url"], "status": f"{estado}, last change {i['pushed_at'][:10]}",
                     "interest": f"{i['stargazers_count']} stars, {lic}", "summary": i.get("description") or ""})
    return fora


def apple(termo, n):
    d = pegar("https://itunes.apple.com/search", {"term": termo, "entity": "software", "limit": 25, "country": "us"})
    return [{"id": f"apple:{i['trackId']}", "name": i["trackName"], "link": i["trackViewUrl"].split("?")[0],
             "status": f"released {i.get('releaseDate', '')[:10]}, updated {i.get('currentVersionReleaseDate', '')[:10]}",
             "interest": f"{i.get('userRatingCount', 0)} ratings", "summary": i.get("description", "")}
            for i in d.get("results", []) if i.get("primaryGenreName") == "Games"][:n]


FONTES = {"steam": steam, "github": github, "apple": apple}


def erro(e):
    if isinstance(e, urllib.error.HTTPError):
        return f"HTTP {e.code}" + (" (limite de buscas ou acesso recusado: espere um minuto e tente de novo)" if e.code in (403, 429) else "")
    return str(getattr(e, "reason", e))[:120]


def main():
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")  # no Windows, a saída lida por outro programa viria em cp1252
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("termos", nargs="+")
    p.add_argument("--in", dest="em", nargs="+", choices=list(FONTES), default=list(FONTES))
    p.add_argument("--n", type=int, default=8, help="máximo por termo e fonte (padrão 8)")
    p.add_argument("--details", dest="detalhes", type=int, default=25, help="quantos da Steam detalhar (padrão 25)")
    p.add_argument("--output", dest="saida", help="grava tudo em JSON")
    a = p.parse_args()
    if not 1 <= a.n <= 50 or a.detalhes < 0:
        p.error("--n vai de 1 a 50, e --details não pode ser negativo")
    termos = list(dict.fromkeys(t.strip() for t in a.termos if t.strip()))
    if not termos:
        p.error("diga pelo menos um termo")
    achados, buscas, falhas = {}, [], []
    for fonte in a.em:
        for k, t in enumerate(termos):
            if k:
                time.sleep(7 if fonte == "github" and not os.environ.get("GITHUB_TOKEN") and len(termos) > 9 else 1)
            try:
                rs = FONTES[fonte](t, a.n)
            except (OSError, ValueError, KeyError) as e:
                falhas.append(f"{fonte}: \"{t}\": {erro(e)}")
                buscas.append({"term": t, "where": fonte, "result": "FALHOU"})
                continue
            buscas.append({"term": t, "where": fonte, "result": len(rs)})
            for r in rs:
                achados.setdefault(r["id"], {**r, "source": fonte, "terms": []})["terms"].append(t)
    ordem = sorted(achados.values(), key=lambda j: (a.em.index(j["source"]), -len(j["terms"])))
    for j in [x for x in ordem if x["source"] == "steam"][: a.detalhes]:
        try:
            if not detalhar_steam(j):
                ordem.remove(j)
        except (OSError, ValueError, KeyError) as e:
            j["status"] = f"details failed: {erro(e)}"
        time.sleep(.4)
    for fonte in a.em:
        js = [j for j in ordem if j["source"] == fonte]
        print(f"\n== {fonte}: {len(js)} candidato(s)")
        for j in js:
            print(f"- {j['name']} | {j.get('status', 'not detailed')} | {j.get('interest', '')}\n  {j['link']}")
            if j.get("summary"):
                print("  " + " ".join(j["summary"].split())[:160])
    vazias = [f"{b['where']}: \"{b['term']}\"" for b in buscas if b["result"] == 0]
    if vazias:
        print("\nSem resultado: " + "; ".join(vazias))
    if falhas:
        print("\nNÃO CONSEGUI OLHAR (não é o mesmo que não existir):\n  " + "\n  ".join(falhas))
    print(f"\n{len(buscas) - len(falhas)} busca(s) feitas. Faltam itch.io, game jams, Google Play, consoles e jogos em desenvolvimento: procure na web.")
    if a.saida:
        s = pathlib.Path(a.saida)
        s.parent.mkdir(parents=True, exist_ok=True)
        s.write_text(json.dumps({"data": HOJE.isoformat(), "buscas": buscas, "falhas": falhas, "achados": ordem}, ensure_ascii=False, indent=1), encoding="utf-8")
        print(f"Gravado em {s}")
    sys.exit(2 if falhas else 0)


if __name__ == "__main__":
    main()
