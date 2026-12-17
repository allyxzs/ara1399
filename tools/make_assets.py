#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic) — gold gallery."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def font(s,b=False,serif=False):
    names=(["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"] if serif
           else ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"])
    p=names[0] if b else names[1]
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
BG=(10,9,6); BG2=(26,21,10); GOLD="#d4af37"; GOLD2="#f6d365"
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=tuple(int(BG[i]+(BG2[i]-BG[i])*y/H) for i in range(3)))
    for cx,cy,r in [(600,60,420),(1150,700,300)]:
        d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=hx(GOLD)+(26,))
    d.rounded_rectangle([48,34,660,92],28,fill=(212,175,55,20),outline=hx(GOLD)+(120,))
    d.text((72,49),"ARA 1399 \u00b7 Supreme Culture Hub",font=font(25,True,True),fill=(255,248,225))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,34,x+60,92],28,fill=hx(GOLD2) if i==0 else (212,175,55,26))
        d.text((x+16,50),lab,font=font(20,True),fill=(23,18,4) if i==0 else (243,234,210))
    d.text((52,112),"100 agents \u00b7 gallery catalog 13xx",font=font(31,True,True),fill=(255,248,225))
    hero(d,t)
    for i,(lab,val) in enumerate([("AGENTS / AGENTES","100"),("THEMES / TEMAS","21"),("ROLES / PAP\u00c9IS","6")]):
        y=180+i*132; d.rounded_rectangle([790,y,1152,y+112],28,fill=(212,175,55,18),outline=hx(GOLD)+(110,))
        d.text((818,y+18),lab,font=font(18,True),fill=hx(GOLD2)); d.text((818,y+48),val,font=font(36,True,True),fill=(255,255,255))
    return img
def hero(d,t):
    d.rectangle([48,170,752,692],fill=(16,13,7,235),outline=hx(GOLD),width=4)
    d.rectangle([62,184,738,678],outline=hx(GOLD)+(110,),width=2)
    d.arc([250,250,550,550],180,360,fill=hx(GOLD2),width=8)
    d.line([(250,400),(550,400)],fill=hx(GOLD),width=5)
    d.text((338,420),"100",font=font(76,True,True),fill=(255,255,255))
    d.text((306,510),"ARA 13xx",font=font(28,True,True),fill=hx(GOLD2))
    names=["Museus","Poesia","Folclore","Teatro","Danca","Cinema","Futuros","Hub"]
    for i,nm in enumerate(names):
        x=84+(i%4)*164; y=586+(i//4)*44
        d.rounded_rectangle([x,y,x+150,y+36],18,fill=(212,175,55,22),outline=hx(GOLD)+(200,),width=2)
        d.text((x+14,y+8),nm,font=font(17,True),fill=(255,248,225))
    sx=84+int(560*t); d.ellipse([sx-9,196,sx+9,214],fill=(255,255,255))
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    fr=[frame(i/11) for i in range(12)]
    fr[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=fr[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
