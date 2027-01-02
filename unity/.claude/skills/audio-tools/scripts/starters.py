#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# dependencies = []
# ///
"""Sons de partida, sem gravação e sem IA: escreve os roteiros do LoopCraft e faz com o ffmpeg o que ele faz melhor.

  uv run starters.py list
  uv run starters.py make wind --to PASTA --loopcraft /caminho/loopcraft-cli     um som pronto, e o .jsonl para mudar
  uv run starters.py write wind --to PASTA                                       só o .jsonl
  uv run starters.py engine --rpm 850 --load 0 --to PASTA                        motor por fórmula, um arquivo por rotação
  uv run starters.py radio VOZ.wav SAIDA.wav --dirt 0.5                          voz de rádio ou megafone
  uv run starters.py loop ENTRADA.wav SAIDA.wav --pre 2 --length 16              fecha a repetição de um som contínuo
  uv run starters.py clean ENTRADA.wav SAIDA.wav [--stereo]                      corta o silêncio do fim e deixa mono

São rascunhos: medem bem, e só uma pessoa ouvindo diz se servem. Precisa do ffmpeg, menos em list e write.
"""
import argparse
import json
import math
import pathlib
import random
import shutil
import subprocess
import sys

PARA = pathlib.Path(".")


def cut(hz): return round(math.log(hz/20)/math.log(1000),4)      # LoopCraft: hz = 20*1000^norm
class S:
    def __init__(s,name,note,bpm):
        s.f=name; s.l=["# "+x for x in note.split("\n")]; s.ch=0; s.auto=0; s.fx={}
        s("file.newFromTemplate",template="empty"); s("transport.tempo",bpm=bpm)
    def __call__(s,id,**p): s.l.append(json.dumps({"id":id,"params":p}))
    def c(s,text): s.l.append("# "+text)
    def add(s,name,kind="triple-osc",insert=None,vol=None,preset=None,pan=None,settings=None,**par):
        i=s.ch; s.ch+=1
        p=dict(kind=kind,name=name)
        if preset: p["preset"]=preset
        s("channel.add",**p)
        for k,v in par.items(): s("channel.param",channel=i,param=k,value=v)
        q={k:v for k,v in (("insert",insert),("volume",vol),("pan",pan)) if v is not None}
        if q: s("channel.set",channel=i,**q)
        if settings: s("channel.settings",channel=i,**settings)
        return i
    def n(s,ch,start,key,len,vel,**k): s("note.add",channel=ch,pattern=0,start=round(start),key=key,len=max(1,round(len)),vel=round(vel,3),**k)
    def eff(s,ins,kind,**par):
        k=s.fx.get(ins,0); s.fx[ins]=k+1
        s("mixer.addEffect",insert=ins,kind=kind)
        for a,b in par.items(): s("mixer.effect",insert=ins,slot=k,param=a,value=b)
        return k
    def mix(s,ins,vol): s("mixer.set",insert=ins,volume=vol)
    def clip(s,L): s("playlist.addClip",track=0,start=0,pattern=0,len=L)
    def curve(s,target,pts):
        s("automation.add",target=target,points=[[round(a),round(b,4)] for a,b in pts],place=True); s.auto+=1
    def save(s): (PARA / s.f).write_text("\n".join(s.l) + "\n", encoding="utf-8", newline="\n")
NOISE=dict(osc1_wave=4,osc2_level=0,osc3_level=0,sustain=1)
def smooth(rnd,L,step,lo,hi,shift=0,pw=1):
    """closed random curve: the last point equals the first, so the loop closes"""
    k=L//step; v=[lo+(hi-lo)*rnd.random()**pw for _ in range(k)]
    v=[(v[i-1]+2*v[i]+v[(i+1)%k])/4 for i in range(k)]
    return v

# Loops: the script writes 2 s of pre-roll + the loop + 1 s that repeats the start. close() joins the ends with a crossfade.
PRE=2
def bed(s,name,start,L,signal=1,**k):
    """long noise. Each note of tone-gen has its own noise; triple-osc repeats the SAME noise in every note, and layers with it add up as one."""
    c=s.add(name,kind="tone-gen",signal=signal,level=-6,**k); s.n(c,start,60,L-start,.8); return c

# 1 WIND --------------------------------------------------------------
def wind():
    T=192; L=16*T; P=PRE*T; ALL=P+L+T; r=random.Random(7)
    s=S("wind.jsonl","Wind loop, 16 s. One wind-speed curve moves three filtered noises, each one a little later than the other:\nbody (low pass), howl (narrow band, rises with speed) and hiss (leaves, only when strong).\nRender the SONG with --tail cut and close it with starters.py loop, --pre 2 --length 16. Calmer or stronger: the volumes of the mixer.",120)
    b=bed(s,"body L",0,ALL,insert=1,pan=-.7); b2=bed(s,"body R",3,ALL,insert=1,pan=.7)
    h=bed(s,"howl",6,ALL,signal=0,insert=2); h2=bed(s,"hiss L",9,ALL,signal=0,insert=3,pan=-.8); i=bed(s,"hiss R",12,ALL,signal=0,insert=3,pan=.8)
    s.eff(1,"filter",mode=0,cutoff=cut(420),resonance=.1); s.eff(1,"filter",mode=1,cutoff=cut(60),resonance=0)
    s.eff(2,"filter",mode=2,cutoff=cut(520),resonance=.86); s.eff(2,"filter",mode=0,cutoff=cut(1800),resonance=0)
    s.eff(3,"filter",mode=1,cutoff=cut(2000),resonance=0); s.eff(3,"filter",mode=0,cutoff=cut(6000),resonance=0)
    s.mix(1,1); s.mix(2,.3); s.mix(3,.06)
    step=192; g=smooth(r,L,step,0,1); k=len(g); mn,mx=min(g),max(g); g=[(x-mn)/(mx-mn) for x in g]
    def pts(f,delay):
        def at(x):
            x%=k; a=int(x); m=x-a; m=(1-math.cos(math.pi*m))/2; return g[a]+(g[(a+1)%k]-g[a])*m
        return [(t*48,f(at((t*48-P-delay)/step))) for t in range(ALL//48+1)]
    s.clip(ALL)
    s.curve({"type":"insert-volume","insert":1},pts(lambda x:.28+.24*x,0))
    s.curve({"type":"effect-param","insert":1,"slot":0,"param":1},pts(lambda x:cut(260*3.4**x),0))
    s.curve({"type":"insert-volume","insert":2},pts(lambda x:.04+.36*x**1.5,40))
    s.curve({"type":"effect-param","insert":2,"slot":0,"param":1},pts(lambda x:cut(380*2.1**x),40))
    s.curve({"type":"insert-volume","insert":3},pts(lambda x:.02+.16*x**2,110))
    s.save()

# 2 RAIN --------------------------------------------------------------
def rain():
    # 480 bpm: 768 ticks a second, so that the grid of the drops is not heard as a note
    T=768; L=16*T; P=PRE*T; ALL=P+L+T; r=random.Random(11)
    s=S("rain.jsonl","Rain loop, 16 s at 480 bpm (768 ticks a second, so that the grid of the drops is not heard as a note): far bed (noise, 1 to 8 kHz),\ndrops on a hard floor (very short noises in four bands) and drops in puddles (short sines, 700 to 2500 Hz).\nRender the SONG with --tail cut and close it with starters.py loop. Light rain: lower the bed and delete half of the drops.",480)
    bed(s,"bed L",0,ALL,signal=0,insert=1,pan=-.8); bed(s,"bed R",5,ALL,signal=0,insert=1,pan=.8)
    bed(s,"roof",10,ALL,signal=1,insert=2)
    ts=[s.add(f"ticks{j+1}",kind="tone-gen",signal=0,level=0,insert=5+j%4,settings=dict(offset=o)) for j,o in enumerate((0,.31,.57,.83,.13,.44,.71,1.03))]
    for j,hz in enumerate((1500,2500,3800,5600)): s.eff(5+j,"filter",mode=2,cutoff=cut(hz),resonance=.3); s.mix(5+j,(1.3,1.1,.95,.8)[j])
    w=s.add("puddle",insert=4,osc1_wave=0,osc2_level=0,attack=.001,decay=.03,sustain=0,release=.01)
    s.eff(1,"filter",mode=1,cutoff=cut(1100),resonance=0); s.eff(1,"filter",mode=0,cutoff=cut(7000),resonance=0)
    s.eff(2,"filter",mode=0,cutoff=cut(450),resonance=0); s.eff(2,"filter",mode=1,cutoff=cut(90),resonance=0)
    s.eff(4,"reverb",size=.3,wet=.12)
    s.mix(1,.11); s.mix(2,.10); s.mix(4,.3)
    def periodic(f,t,*a,**k):   # t inside the loop; the same drop in the pre-roll and after the end
        for q in (t,t+P,t+P+L):
            q=q-L if q>=ALL and q-L>=0 else q
        for m in (-1,0,1):
            q=P+t+m*L
            if 0<=q<ALL-4: s.n(f,q,*a,**k)
    for x in range(640): periodic(ts[x%8],r.uniform(0,L),60,r.choice((1,2,2,3)),.08+.92*r.random()**4,pan=round(r.uniform(-.9,.9),2))
    for x in range(60): periodic(w,r.uniform(0,L),r.randint(77,99),30,.15+.6*r.random()**2,pan=round(r.uniform(-.7,.7),2))
    s.clip(ALL); s.save()

# 3 CRICKETS ----------------------------------------------------------
def crickets():
    # 480 bpm: 1 tick = 1.3 ms
    T=768; L=16*T; r=random.Random(5)
    s=S("crickets.jsonl","Night insects loop, 16 s at 480 bpm (1 tick = 1.3 ms). Each cricket is a pure sine of 4 to 5 kHz cut in pulses of about 17 ms, 3 or 4 to a chirp.\nThree of them with their own pitch, rhythm and place, and one far trill. No bed: mix it over wind.jsonl or a recording of the night.\nRender the SONG with --tail wrap: it closes by itself, because there is no long noise.",480)
    A=dict(osc1_wave=0,osc2_level=0,attack=.005,decay=.02,sustain=.8,release=.007)
    who=[("near",108,-.45,.5,4,28,.62,0),("mid",110,.5,.26,3,26,.81,35),("far",107,.1,.12,4,30,.55,-30)]
    for name,key,pan,vol,n,gap,per,cents in who:
        c=s.add(name,insert=1,vol=vol,pan=pan,settings=dict(fine=cents),**A); t=r.uniform(0,60)
        while t<L-n*gap-40:
            for j in range(n): s.n(c,t+j*gap,key,12,(.5,.8,1,.9)[j]*r.uniform(.9,1))
            t+=per*T*r.uniform(.96,1.04)
            if r.random()<.07: t+=T*r.uniform(1,2.4)   # it stops sometimes
    c=s.add("trill",insert=1,vol=.05,pan=-.8,**{**A,"release":.008})
    for j in range(L//24): s.n(c,j*24,112,12,.75+.2*math.sin(2*math.pi*j*24/L*3))   # 32 pulses a second
    s.eff(1,"reverb",size=.5,wet=.2,damp=.5); s.mix(1,.8); s.clip(L); s.save()

# 6 EXPLOSION ---------------------------------------------------------
def explosion():
    r=random.Random(3); T=192; L=768
    s=S("explosion.jsonl","Explosion, 4 s: crack (wide noise, 40 ms), pressure wave (low sine that falls), fireball (noise whose filter closes from 7 kHz to 90 Hz),\nrumble and debris (small noises, fewer and fewer). Render the SONG with --tail 1.5. Bigger: lower the keys and make the curve slower.",120)
    k=s.add("crack",insert=1,**{**NOISE,"sustain":0},attack=0,decay=.06,release=.02)
    d=s.add("pressure",kind="drum-synth",insert=2,preset="Deep Kick",decay=2.4,tune=0)
    f=bed(s,"fireball",1,620,signal=1,insert=3); m=bed(s,"rumble",4,740,signal=2,insert=4)
    g=s.add("debris",kind="tone-gen",signal=0,level=0,insert=5)
    s.n(k,0,60,14,1); s.n(d,0,43,300,1); s.n(d,9,38,300,.6)
    t=60
    for x in range(60):
        t+=r.expovariate(1/6)*(1+x/20)
        if t>540: break
        s.n(g,t,60,r.randint(1,4),(.1+.7*r.random()**2)*(1-t/800),pan=round(r.uniform(-.8,.8),2),cutoff=round(r.uniform(-.45,-.1),2))
    s.eff(2,"distortion",drive=.5,level=.8,tone=.4)
    s.eff(3,"filter",mode=0,cutoff=cut(7000),resonance=.1); s.eff(3,"distortion",drive=.4,level=.8,tone=.7)
    s.eff(4,"filter",mode=0,cutoff=cut(120),resonance=.1); s.eff(5,"filter",mode=0,cutoff=cut(3200),resonance=.1); s.eff(5,"reverb",size=.6,wet=.35)
    s.eff(0,"reverb",size=.75,wet=.10,damp=.7); s.eff(0,"filter",mode=1,cutoff=cut(34),resonance=0); s.eff(0,"filter",mode=1,cutoff=cut(30),resonance=0); s.eff(0,"limiter",gain=5,ceiling=-3,release=120)
    for i,v in ((1,.9),(2,.85),(5,.22)): s.mix(i,v)
    s.clip(L)
    s.curve({"type":"effect-param","insert":3,"slot":0,"param":1},[(0,cut(7000)),(20,cut(3000)),(80,cut(1000)),(220,cut(380)),(480,cut(140)),(L,cut(90))])
    s.curve({"type":"insert-volume","insert":3},[(0,.42),(30,.40),(120,.26),(300,.13),(520,.05),(L,0)])
    s.curve({"type":"insert-volume","insert":4},[(0,0),(30,.35),(160,.42),(420,.2),(L,0)])
    s.save()

# 7 MODAL IMPACTS -----------------------------------------------------
def modal(f,note,base,modes,hit_hz,hit_decay,hit_vol,rev=.1,length=400):
    """modes: groups of three partials (ratio, level) with one decay time. Each group is one channel with three sines."""
    s=S(f,note,120)
    for gi,(dec,parts,vol) in enumerate(modes):
        center=base*parts[1][0]; key=round(69+12*math.log2(center/440)); par={}
        for o,(ratio,lev) in enumerate(parts,1):
            c=1200*math.log2(base*ratio/440)-(key-69)*100; co=max(-24,min(24,round(c/100))); fi=round(c-co*100)
            assert abs(fi)<=100,(f,ratio)
            par.update({f"osc{o}_wave":0,f"osc{o}_coarse":co,f"osc{o}_fine":fi,f"osc{o}_level":lev})
        c=s.add(f"modes{gi+1}",insert=1,vol=vol,attack=0,decay=dec,sustain=0,release=.05,**par); s.n(c,0,key,length,.9)
    h=s.add("contact",insert=2,vol=1,**{**NOISE,"sustain":0},attack=0,decay=hit_decay,release=.004,cutoff=cut(hit_hz),resonance=.2); s.n(h,0,60,4,1)
    s.mix(1,.5); s.mix(2,hit_vol)
    if rev: s.eff(1,"reverb",size=.3,wet=rev)
    s.save()
def impacts():
    n="Built from its modes: each partial is a sine with its own decay, and the short noise is the contact. Change: base key (size), decays (material), noise (hardness).\nRender the PATTERN with --tail 1."
    # free-free bar: 1, 2.757, 5.404, 8.933, 13.34 plus split pairs that beat (plate/tube)
    modal("metal_hit.jsonl","Metal hit (bar or thick plate). "+n,310,[
        (1.7,[(1,1),(1.012,.7),(1.52,.45)],.6),(1.1,[(2.38,.6),(2.757,1),(2.79,.6)],.5),
        (.6,[(4.12,.5),(5.404,1),(5.47,.5)],.4),(.32,[(7.1,.6),(8.933,1),(11.2,.7)],.4),(.18,[(13.34,1),(15.7,.8),(18.64,.7)],.35)],7000,.02,.6)
    modal("wood_hit.jsonl","Wood hit. "+n,240,[
        (.11,[(1,1),(1.02,.3),(1.9,.4)],.7),(.06,[(2.4,.6),(2.757,1),(3.6,.5)],.5),(.03,[(4.7,.5),(5.404,1),(6.9,.5)],.4)],2200,.012,.5,.05,60)
    modal("glass_hit.jsonl","Glass hit. "+n,1450,[
        (.8,[(1,1),(1.006,.5),(1.6,.3)],.5),(.5,[(2.32,1),(2.34,.5),(2.9,.4)],.5),(.25,[(4.25,1),(4.3,.4),(5.1,.4)],.35)],12000,.006,.35)

# 8 UI ----------------------------------------------------------------
def ui():
    for f,note,wave,notes in (
      ("ui_confirm.jsonl","UI confirm: two quick notes going UP a fifth, soft wave. Render the PATTERN with --tail 0.2. Family: keep the instrument, change only the notes.",1,[(0,79,10,.7),(13,86,24,.8)]),
      ("ui_deny.jsonl","UI deny: the same instrument lower, two notes going DOWN a minor second, squarer. Render the PATTERN with --tail 0.2.",3,[(0,58,12,.75),(17,57,26,.8)])):
        s=S(f,note,120)
        c=s.add("ui",insert=1,osc1_wave=wave,osc2_wave=0,osc2_level=.4,osc2_coarse=12 if wave==1 else 0,osc2_fine=0,osc3_level=0,attack=.002,decay=.16,sustain=0,release=.03,cutoff=cut(6000 if wave==1 else 1500),resonance=.1)
        for a,k,l,v in notes: s.n(c,a,k,l,v)
        s.mix(1,.5); s.save()


# nome: (o que é, função que escreve, como se renderiza, limite honesto)
SONS = {
    "wind": ("vento, repetição de 16 s", wind, "loop", "sem folhas nem cerca: grave por cima"),
    "rain": ("chuva, repetição de 16 s", rain, "loop", "a mais fraca: só ao fundo, pode soar como chiado"),
    "crickets": ("grilos, repetição de 16 s", crickets, "wrap", "som quase puro, combina com síntese. Deixe baixo"),
    "explosion": ("explosão", explosion, "song", "pouco impacto sozinha: ponha uma gravação por cima"),
    "metal_hit": ("batida em metal", impacts, "hit", "limpa como um sino: some raspado e chocalho gravados"),
    "wood_hit": ("batida em madeira", impacts, "hit", "curta e limpa"),
    "glass_hit": ("batida em vidro", impacts, "hit", "é um tinido, não um vidro que quebra"),
    "ui_confirm": ("interface: aceito", ui, "ui", "mude as notas e guarde o instrumento"),
    "ui_deny": ("interface: recusado", ui, "ui", "mude as notas e guarde o instrumento"),
}


def ff(*args):
    r = subprocess.run(["ffmpeg", "-v", "error", "-y", *map(str, args)], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if r.returncode:
        sys.exit(f"Erro no ffmpeg: {r.stderr.strip()[:400]}")


def fechar(entrada, saida, antes, tamanho, cruza=1.0):
    """Pega o trecho e mistura o que vem depois do fim sobre o começo. Ruído contínuo não fecha com --tail wrap."""
    fim = antes + tamanho
    ff("-i", entrada, "-filter_complex",
       f"asplit[a][b];[a]atrim={antes}:{fim},asetpts=N/SR/TB,afade=t=in:d={cruza}:curve=qsin[h];"
       f"[b]atrim={fim}:{fim + cruza},asetpts=N/SR/TB,afade=t=out:d={cruza}:curve=qsin[t];"
       "[h][t]amix=inputs=2:duration=first:normalize=0[o]", "-map", "[o]", "-c:a", "pcm_s24le", saida)


def limpar(entrada, saida, canais=1):
    ff("-i", entrada, "-af", "areverse,silenceremove=start_periods=1:start_threshold=-60dB,afade=d=0.01,areverse", "-ac", canais, "-ar", 48000, "-c:a", "pcm_s24le", saida)


def fazer(nome, loopcraft):
    _, escrever, jeito, limite = SONS[nome]
    escrever()
    roteiro, cru, pronto = PARA / f"{nome}.jsonl", PARA / f"{nome}_raw.wav", PARA / f"{nome}.wav"
    modo = {"loop": ["--tail", "cut", "--normalize", "-6"], "wrap": ["--tail", "wrap", "--normalize", "-6"], "song": ["--tail", "1.5", "--normalize", "-3"],
            "hit": ["--pattern", "--tail", "1", "--normalize", "-3"], "ui": ["--pattern", "--tail", "0.2", "--normalize", "-6"]}[jeito]
    try:
        r = subprocess.run([loopcraft, "script", str(roteiro), "--bounce", str(cru), "--bits", "24", "--quiet", *modo], capture_output=True, text=True, encoding="utf-8", errors="replace")
    except OSError as e:
        sys.exit(f"Erro: não consegui rodar o LoopCraft ({e.strerror}). Veja references/crafts.md, ou use write e abra o .jsonl depois.")
    if r.returncode:
        sys.exit(f"Erro no LoopCraft: {r.stderr.strip()[:400]}")
    if jeito == "loop":
        fechar(cru, pronto, PRE, 16)
    elif jeito == "wrap":
        shutil.copy(cru, pronto)
    else:
        limpar(cru, pronto, 2 if jeito == "song" else 1)
    cru.unlink()
    print(f"{pronto}\n  Limite: {limite}.")


def motor(rpm, carga, saida, cilindros=4, semente=1, volume=None):
    """Quatro tempos: um ciclo são duas voltas. A repetição tem ciclos inteiros, e cada explosão tem a sua força."""
    n = int(4 * rpm / 120 + .5)
    tam = int(n * 120 / rpm * 48000 + .5)
    volume = volume or max(.3, .9 - .85 * carga ** .5)
    c = f"({n}*n/{tam})"
    f = f"mod({c}*{cilindros},{n * cilindros})"
    h = f"abs(mod(sin((floor({f})+{semente})*12.9898)*4375.85,1))"
    g = f"abs(mod(sin((mod(floor({f}),{cilindros})+{semente})*78.233)*1375.3,1))"
    p = f"mod({f},1)"
    a = f"(1-(0.45-0.25*{carga})*{h}-0.35*{g})"
    e1 = f"{a}*(exp(-{p}*(9-5*{carga}))-exp(-{p}*60))"
    e = f"1.6*{e1}+0.12*sin(2*PI*{c}*{cilindros}/2)+({carga}*0.45+0.15)*(random(0)*2-1)*{a}*exp(-{p}*5)"
    x = 4800
    ff("-f", "lavfi", "-i", f"aevalsrc=exprs='{e}':s=48000:d=12", "-filter_complex",
       "[0]highpass=f=35,asplit=5[d][r1][r2][r3][r4];"
       "[r1]bandpass=f=95:w=45:width_type=h,volume=1.6[a1];[r2]bandpass=f=210:w=90:width_type=h,volume=1.3[a2];"
       "[r3]bandpass=f=470:w=160:width_type=h,volume=2.4[a3];[r4]bandpass=f=1024:w=500:width_type=h,volume=3[a4];"
       f"[d]volume=0.25[d0];[d0][a1][a2][a3][a4]amix=inputs=5:normalize=0,volume={1.2 + 1.6 * carga},asoftclip=type=tanh,highpass=f=30,lowpass=f={int(1800 + 5200 * carga)},"
       f"atrim=start_sample={tam},asetpts=N/SR/TB,asplit[x][y];[x]atrim=start_sample={tam}:end_sample={tam + x},asetpts=N/SR/TB,afade=t=out:ss=0:ns={x}:curve=tri[t];"
       f"[y]atrim=end_sample={tam},asetpts=N/SR/TB,afade=t=in:ss=0:ns={x}:curve=tri[h];[h][t]amix=inputs=2:duration=first:normalize=0,volume={volume}[o]",
       "-map", "[o]", "-ac", 1, "-c:a", "pcm_s24le", saida)
    print(saida)


def radio(entrada, saida, sujo):
    """Faixa de 300 a 3400 Hz, compressão forte, distorção, poucos bits, ruído, estalo da tecla e chiado do fim."""
    r = subprocess.run(["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(entrada)], capture_output=True, text=True)
    if r.returncode or not r.stdout.strip():
        sys.exit(f"Erro: não li {entrada}.")
    t = float(r.stdout)
    fim, tudo = t + .15, t + .42
    ff("-i", entrada, "-f", "lavfi", "-i", f"anoisesrc=c=white:r=48000:a=0.5:d={tudo}:seed=4", "-f", "lavfi", "-i", f"anoisesrc=c=white:r=48000:a=0.8:d={tudo}:seed=9", "-filter_complex",
       "[0]aresample=48000,aformat=channel_layouts=mono,highpass=f=300,highpass=f=300,lowpass=f=3400,lowpass=f=3400,"
       f"acompressor=threshold=-30dB:ratio=8:attack=3:release=80:makeup=8,volume={1 + 5 * sujo},asoftclip=type=atan,"
       f"acrusher=bits={int(12 - 6 * sujo)}:mode=log:samples={int(1 + 4 * sujo)}:mix=0.6,adelay=120,apad=whole_dur={tudo}[v];"
       f"[1]volume={.01 + .05 * sujo}[n];"
       f"[2]volume='if(lt(t,0.03),0.5*exp(-t*120),if(gt(t,{fim}),0.55*(1-exp(-(t-{fim})*400))*if(lt(t,{fim}+0.2),1,exp(-(t-{fim}-0.2)*90)),0))':eval=frame,asetnsamples=64[k];"
       "[v][n][k]amix=inputs=3:normalize=0,highpass=f=300,highpass=f=300,equalizer=f=2000:t=q:w=1:g=8,lowpass=f=3400,lowpass=f=3400,lowpass=f=3600,"
       f"alimiter=limit=0.5:level=0,afade=t=out:st={tudo - .02}:d=0.02[o]", "-map", "[o]", "-ac", 1, "-ar", 48000, "-c:a", "pcm_s24le", saida)
    print(saida)


def main():
    global PARA
    for x in (sys.stdout, sys.stderr):
        x.reconfigure(encoding="utf-8")
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    s = p.add_subparsers(dest="acao", required=True)
    s.add_parser("list")
    for n in ("make", "write"):
        q = s.add_parser(n)
        q.add_argument("nome", choices=list(SONS))
        q.add_argument("--to", dest="para", required=True)
        if n == "make":
            q.add_argument("--loopcraft", default="loopcraft-cli")
    e = s.add_parser("engine")
    e.add_argument("--rpm", type=float, required=True)
    e.add_argument("--load", dest="carga", type=float, default=0, help="de 0, solto, a 1, acelerando")
    e.add_argument("--cylinders", dest="cilindros", type=int, default=4)
    e.add_argument("--seed", dest="semente", type=int, default=1, help="outro número, outro carro")
    e.add_argument("--to", dest="para", required=True)
    for n in ("radio", "loop", "clean"):
        q = s.add_parser(n)
        q.add_argument("entrada")
        q.add_argument("saida")
        if n == "radio":
            q.add_argument("--dirt", dest="sujo", type=float, default=.5, help="de 0, limpo, a 1, quase perdido")
        if n == "loop":
            q.add_argument("--pre", dest="antes", type=float, default=0)
            q.add_argument("--length", dest="tamanho", type=float, required=True, help="em segundos. A entrada precisa de mais 1 s depois disso")
        if n == "clean":
            q.add_argument("--stereo", dest="canais", action="store_const", const=2, default=1)
    a = p.parse_args()
    if a.acao == "list":
        return print("\n".join(f"{n:<11} {o}. {lim}" for n, (o, _, _, lim) in SONS.items()))
    if a.acao != "write" and not (shutil.which("ffmpeg") and shutil.which("ffprobe")):
        sys.exit("Erro: instale o ffmpeg. Windows: winget install Gyan.FFmpeg. macOS: brew install ffmpeg. Linux: pelo gerenciador de pacotes.")
    if hasattr(a, "saida"):
        if pathlib.Path(a.entrada).resolve() == pathlib.Path(a.saida).resolve():
            sys.exit("Erro: a saída não pode ser o próprio original.")
        if not pathlib.Path(a.entrada).is_file():
            sys.exit(f"Erro: não achei {a.entrada}.")
        pathlib.Path(a.saida).parent.mkdir(parents=True, exist_ok=True)
    if a.acao == "radio":
        return radio(a.entrada, a.saida, min(1, max(0, a.sujo)))
    if a.acao in ("loop", "clean"):
        fechar(a.entrada, a.saida, a.antes, a.tamanho) if a.acao == "loop" else limpar(a.entrada, a.saida, a.canais)
        return print(a.saida)
    PARA = pathlib.Path(a.para)
    PARA.mkdir(parents=True, exist_ok=True)
    if a.acao == "engine":
        if not 300 <= a.rpm <= 9000 or not 0 <= a.carga <= 1:
            sys.exit("Erro: --rpm vai de 300 a 9000, e --load de 0 a 1.")
        return motor(a.rpm, a.carga, PARA / f"engine_{int(a.rpm)}.wav", a.cilindros, a.semente)
    if a.acao == "make":
        return fazer(a.nome, a.loopcraft)
    SONS[a.nome][1]()
    print(PARA / f"{a.nome}.jsonl")


if __name__ == "__main__":
    main()
