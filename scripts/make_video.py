#!/usr/bin/env python3
"""Render the SolvencyProof demo video frames (1280x720) from real on-chain data."""
import os
from PIL import Image, ImageDraw, ImageFont

W, H = 1280, 720
BG = (12, 14, 20); CARD = (21, 25, 38); INK = (231, 236, 243)
MUT = (138, 147, 166); ACC = (246, 166, 35); OK = (57, 217, 138); BAD = (255, 92, 108)
LINE = (34, 40, 56)
FD = "/usr/share/fonts/truetype/dejavu/"
def F(name, sz): return ImageFont.truetype(FD + name, sz)
SANS=lambda s:F("DejaVuSans.ttf",s); BOLD=lambda s:F("DejaVuSans-Bold.ttf",s); MONO=lambda s:F("DejaVuSansMono.ttf",s)
OUT="/tmp/vid/frames"; os.makedirs(OUT, exist_ok=True)

def base():
    img = Image.new("RGB", (W, H), BG); return img, ImageDraw.Draw(img)
def center(d, y, text, font, fill=INK):
    w = d.textlength(text, font=font); d.text(((W-w)//2, y), text, font=font, fill=fill); return w
def chip(d, x, y, text, fill=ACC):
    f = BOLD(20); w = d.textlength(text, font=f)
    d.rounded_rectangle([x, y, x+w+28, y+38], 19, outline=fill, width=2)
    d.text((x+14, y+7), text, font=f, fill=fill); return w+28
def card(d, box, fill=CARD, outline=LINE):
    d.rounded_rectangle(box, 16, fill=fill, outline=outline, width=1)

slides = []

# 1 Title
img, d = base()
d.rectangle([0,0,W,6], fill=ACC)
center(d, 250, "SolvencyProof", BOLD(78), INK)
center(d, 345, "Zero-Knowledge Proof-of-Reserves on Stellar", SANS(30), MUT)
fchip = BOLD(22); t="STELLAR · BLS12-381 · GROTH16 · SOROBAN"
w=d.textlength(t,font=fchip); d.rounded_rectangle([(W-w)//2-18,430,(W+w)//2+18,478],24,outline=ACC,width=2)
d.text(((W-w)//2,440),t,font=fchip,fill=ACC)
center(d, 540, "Prove what's true. Reveal nothing.", SANS(26), INK)
slides.append((img, 4.0))

# 2 Problem
img, d = base()
center(d, 90, "The problem", BOLD(46), ACC)
lines = ["After FTX, every custodian and stablecoin issuer faces",
         "the same demand: prove your reserves cover what",
         "customers are owed.",
         "",
         "But publishing every customer balance is a privacy",
         "and competitive disaster."]
y=210
for ln in lines:
    center(d, y, ln, SANS(30), INK if ln else MUT); y+=52
center(d, 560, "SolvencyProof proves solvency — without revealing a single balance.", SANS(26), OK)
slides.append((img, 6.0))

# 3 How it works (3 steps)
img, d = base()
center(d, 80, "How it works", BOLD(46), ACC)
steps = [("1","Private ledger","Issuer's customer balances\n+ total reserves. Never leave\nthe issuer.",MUT),
         ("2","Circom Groth16","An off-chain ZK circuit proves\nreserves >= sum(liabilities).\nOutputs one bit: solvent.",ACC),
         ("3","Soroban verifies","The contract checks the proof\non-chain (BLS12-381) and records\na timestamped attestation.",OK)]
bw=380; gap=20; x0=(W-(bw*3+gap*2))//2; y0=200
for i,(n,t,body,col) in enumerate(steps):
    x=x0+i*(bw+gap); card(d,[x,y0,x+bw,y0+320])
    d.ellipse([x+24,y0+24,x+72,y0+72],outline=col,width=3); d.text((x+40,y0+34),n,font=BOLD(28),fill=col)
    d.text((x+24,y0+96),t,font=BOLD(26),fill=INK)
    yy=y0+150
    for bl in body.split("\n"): d.text((x+24,yy),bl,font=SANS(20),fill=MUT); yy+=30
    if i<2: d.text((x+bw+1,y0+150),"→",font=BOLD(30),fill=ACC)
center(d, 560, "The ZK is load-bearing: remove it and you leak every balance — or record a lie.", SANS(24), INK)
slides.append((img, 7.0))

# 4 The circuit
img, d = base()
center(d, 70, "The circuit  ·  solvency.circom", BOLD(40), ACC)
code = ["template Solvency(N, nBits) {",
        "    signal input  balances[N];   // private",
        "    signal input  reserves;      // private",
        "    signal output solvent;       // public (0/1)",
        "",
        "    // range-check inputs, sum liabilities,",
        "    // then: reserves >= sum(balances) ?",
        "    component ge = GreaterEqThan(nBits + 8);",
        "    ge.in[0] <== reserves;",
        "    ge.in[1] <== total;",
        "    solvent  <== ge.out;",
        "}"]
card(d,[150,150,W-150,560])
y=178
for ln in code:
    col = MUT if "//" in ln else INK
    if "solvent" in ln and "<==" in ln: col=OK
    d.text((185,y),ln,font=MONO(22),fill=col); y+=32
center(d, 590, "663 constraints · compiles with circom 2.2.3 · BLS12-381", SANS(22), MUT)
slides.append((img, 6.0))

# 5 Frontend: solvent vs insolvent
img, d = base()
center(d, 70, "Issuer generates a proof — in the browser", BOLD(38), ACC)
# two panels
for i,(title,val,verdict,col,bal) in enumerate([
    ("SOLVENT","reserves 30,000","✓ reserves ≥ liabilities  →  solvent = 1",OK,"liabilities total 24,880"),
    ("INSOLVENT","reserves 20,000","✗ reserves < liabilities  →  solvent = 0",BAD,"liabilities total 24,880")]):
    x=110+i*540; card(d,[x,160,x+500,520],outline=col)
    d.text((x+28,186),"balances: 1000, 2500, 300, 7500,",font=MONO(18),fill=MUT)
    d.text((x+28,212),"          120, 4400, 60, 9000",font=MONO(18),fill=MUT)
    d.text((x+28,260),val+"  (private)",font=MONO(20),fill=INK)
    d.text((x+28,300),bal,font=MONO(18),fill=MUT)
    d.rounded_rectangle([x+28,360,x+472,470],12,fill=(col[0]//8,col[1]//8,col[2]//8),outline=col,width=2)
    d.text((x+48,378),title,font=BOLD(34),fill=col)
    d.text((x+48,430),verdict,font=SANS(19),fill=col)
center(d, 560, "Balances never leave the page. Only the proof + the 1-bit verdict do.", SANS(24), INK)
slides.append((img, 6.5))

# 6 Live on-chain
img, d = base()
center(d, 80, "Verified live on Stellar testnet", BOLD(44), ACC)
card(d,[150,180,W-150,430])
d.text((185,205),"Soroban contract",font=SANS(22),fill=MUT)
d.text((185,242),"CBIJR7HWRYJWKXT3DZLCC3YV6BVIE",font=MONO(26),fill=INK)
d.text((185,278),"YK56UYWSNZLWB6RBNJ5Z77YHC72",font=MONO(26),fill=INK)
d.text((185,335),"stellar.expert/explorer/testnet/contract/CBIJR7HW...",font=MONO(20),fill=ACC)
d.text((185,372),"proof verified on-chain via native BLS12-381 pairing_check",font=SANS(20),fill=OK)
center(d, 470, "A real Groth16 proof, checked inside the smart contract.", SANS(26), INK)
slides.append((img, 6.0))

# 7 Real attestation
img, d = base()
center(d, 80, "The attestation is recorded on-chain", BOLD(40), ACC)
card(d,[200,190,W-200,420])
d.text((235,220),"get_attestation(0)  →",font=MONO(24),fill=MUT)
d.text((235,270),'{ "id": 0,',font=MONO(26),fill=INK)
d.text((235,306),'  "solvent": true,',font=MONO(26),fill=OK)
d.text((235,342),'  "ledger": 3239476,',font=MONO(26),fill=INK)
d.text((235,378),'  "timestamp": 1782211178 }',font=MONO(26),fill=INK)
center(d, 470, "Immutable, timestamped, publicly auditable. No balances anywhere on the ledger.", SANS(24), MUT)
slides.append((img, 6.0))

# 8 Money shot: rejection
img, d = base()
center(d, 90, "Try to fake it?  The contract rejects it.", BOLD(40), BAD)
card(d,[200,200,W-200,420],outline=BAD)
d.text((235,230),"submit_attestation( insolvent proof )",font=MONO(24),fill=MUT)
d.text((235,290),"→  Error(Contract, #8)  NotSolvent",font=MONO(28),fill=BAD)
d.text((235,345),"proof is cryptographically valid — but solvent = 0",font=SANS(22),fill=INK)
center(d, 470, "Valid proof, false claim → refused on-chain. That's ZK doing the work.", SANS(26), INK)
slides.append((img, 6.0))

# 9 Close
img, d = base()
d.rectangle([0,H-6,W,H], fill=ACC)
center(d, 230, "Real-world ZK, doing real work, on Stellar.", BOLD(44), INK)
center(d, 320, "SolvencyProof", BOLD(60), ACC)
center(d, 430, "Circom Groth16 · BLS12-381 · Soroban attestations", SANS(26), MUT)
center(d, 480, "Open source · live on testnet", SANS(24), OK)
slides.append((img, 4.0))

# save frames + write durations
manifest=[]
for i,(img,dur) in enumerate(slides):
    p=f"{OUT}/s{i:02d}.png"; img.save(p); manifest.append((p,dur))
with open("/tmp/vid/manifest.txt","w") as f:
    for p,dur in manifest: f.write(f"{p}\t{dur}\n")
print("rendered", len(slides), "slides, total", round(sum(d for _,d in slides),1), "s")
