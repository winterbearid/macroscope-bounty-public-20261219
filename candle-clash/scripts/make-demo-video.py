#!/usr/bin/env python3
"""Render Candle Clash demo video (gameplay sim + architecture) with PIL+ffmpeg."""
import subprocess, os, random
from PIL import Image, ImageDraw, ImageFont
W,H=1280,720; FPS=10
OUT=os.path.expanduser("~/workspace/magicblock/candle-clash/demo.mp4")
def font(sz,bold=True):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,sz)
    return ImageFont.load_default()
random.seed(42)
candles=[]; price=100.0
for i in range(10):
    o=price; c=o+random.uniform(-4,4.6); candles.append((o,max(o,c)+random.uniform(0,1.5),min(o,c)-random.uniform(0,1.5),c)); price=c
picks=[1 if c[3]>c[0] else -1 for c in candles]; picks[3]*=-1  # one miss for drama
frames=[]
def base(title,sub=""):
    im=Image.new("RGB",(W,H),(13,17,28)); d=ImageDraw.Draw(im)
    d.text((60,40),title,font=font(54),fill=(255,210,80))
    if sub: d.text((60,115),sub,font=font(30,False),fill=(200,210,230))
    return im,d
# title 3s
for _ in range(30):
    im,d=base("CANDLE CLASH","60-second green/red candle prediction duels")
    d.text((60,260),"Next candle — GREEN or RED? You have 6 seconds.",font=font(40),fill=(255,255,255))
    d.text((60,340),"Play the Market: Entertainment Finance",font=font(32,False),fill=(120,220,160))
    d.text((60,420),"MagicBlock Solana Blitz v11",font=font(32,False),fill=(160,180,255))
    frames.append(im)
score=streak=0
for i,(o,hi,lo,c) in enumerate(candles):
    green=c>o; correct=(picks[i]==(1 if green else -1))
    if correct: score+=100+25*streak; streak+=1
    else: streak=0
    chest = streak>=3
    for f in range(20):  # 2s per candle
        im,d=base(f"Candle {i+1}/10",f"Score {score}   Streak {streak}   Pick: {'GREEN' if picks[i]>0 else 'RED'}")
        # chart
        allp=[x for cd in candles[:i+1] for x in cd]; mn,mx=min(allp)-2,max(allp)+2
        for j,(oo,hh,ll,cc) in enumerate(candles[:i+1]):
            x=120+j*105; col=(40,200,110) if cc>oo else (230,70,80)
            y=lambda v: 620-(v-mn)/(mx-mn)*380
            d.line([(x+30,y(hh)),(x+30,y( ll))],fill=col,width=4)
            d.rectangle([x,y(max(oo,cc)),x+60,y(min(oo,cc))],fill=col)
        if f>8:
            d.text((60,640),("CORRECT! +points" if correct else "MISS — streak reset"),font=font(36),fill=(40,220,120) if correct else (240,90,90))
        if chest and f>12:
            d.text((700,640),"CHEST OPENED (VRF roll) +150",font=font(32),fill=(255,210,80))
        frames.append(im)
    if chest: score+=150; streak=0
# architecture 6s
for _ in range(60):
    im,d=base("How it works — MagicBlock stack")
    lines=["1. create_round on Solana base layer",
           "2. delegate Round PDA -> Ephemeral Rollup (instant, zero-fee)",
           "3. session key signs every pick — zero wallet popups",
           "4. streak chest = MagicBlock VRF callback (verifiable)",
           "5. finish_and_commit -> score back on Solana",
           "", f"Final score: {score} pts", "", "Candle Clash. Play the market."]
    for k,l in enumerate(lines): d.text((60,200+k*52),l,font=font(34),fill=(235,240,255))
    frames.append(im)
proc=subprocess.Popen(["ffmpeg","-y","-f","rawvideo","-pix_fmt","rgb24","-s",f"{W}x{H}","-r",str(FPS),"-i","-","-c:v","libx264","-pix_fmt","yuv420p","-crf","20",OUT],stdin=subprocess.PIPE,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
for im in frames: proc.stdin.write(im.tobytes())
proc.stdin.close(); proc.wait()
print(OUT, os.path.getsize(OUT), "bytes", len(frames)/FPS, "sec")
