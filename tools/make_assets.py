#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL). Reflects the dark UI."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#94a3b8"; TITLE="ARA 1519 — Digital Evidence Log"; KIND="chain"
STATS=[('Entries', '3'), ('Valid', 'yes'), ('Broken', '0'), ('Hash', 'SHA-256')]
def font(size,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,size)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def hero(d,cx,cy,s,frac):
    acc=hexrgb(ACC)
    if KIND=="gauge":
        d.arc([cx-150*s,cy-110*s,cx+150*s,cy+130*s],180,360,fill=(60,70,66),width=int(26*s))
        d.arc([cx-150*s,cy-110*s,cx+150*s,cy+130*s],180,180+180*frac,fill=acc,width=int(26*s))
    elif KIND=="shield":
        d.polygon([(cx,cy-120*s),(cx+95*s,cy-85*s),(cx+95*s,cy+20*s),(cx,cy+120*s),(cx-95*s,cy+20*s),(cx-95*s,cy-85*s)],outline=acc,width=int(8*s))
        d.line([(cx-40*s,cy),(cx-10*s,cy+34*s),(cx+48*s,cy-42*s)],fill=acc,width=int(10*s))
    elif KIND=="stamp":
        d.rounded_rectangle([cx-170*s,cy-80*s,cx+170*s,cy+80*s],radius=int(18*s),outline=acc,width=int(7*s))
        d.rounded_rectangle([cx-150*s,cy-62*s,cx+150*s,cy+62*s],radius=int(12*s),outline=acc,width=int(3*s))
        t="LGPD - GDPR"; f=font(int(34*s),True); d.text((cx-d.textlength(t,font=f)/2,cy-20*s),t,font=f,fill=acc)
    elif KIND=="chain":
        for i in range(4):
            x=cx-190*s+i*105*s
            d.rounded_rectangle([x,cy-42*s,x+150*s,cy+42*s],radius=int(42*s),outline=acc,width=int(11*s))
    else: # scale
        d.line([(cx-180*s,cy-70*s),(cx+180*s,cy-95*s)],fill=acc,width=int(9*s))
        d.line([(cx,cy-82*s),(cx,cy+95*s)],fill=(200,215,208),width=int(9*s))
        for px,py in [(cx-180*s,cy-70*s),(cx+180*s,cy-95*s)]:
            d.line([(px,py),(px-55*s,py+70*s)],fill=acc,width=int(5*s)); d.line([(px,py),(px+55*s,py+70*s)],fill=acc,width=int(5*s))
            d.arc([px-60*s,py+38*s,px+60*s,py+105*s],0,180,fill=acc,width=int(7*s))
def frame(w,h,frac):
    img=Image.new("RGB",(w,h),(10,15,20)); d=ImageDraw.Draw(img); s=w/1200
    d.ellipse([-200*s,-260*s,560*s,300*s],fill=tuple(int(c*0.28) for c in hexrgb(ACC)))
    d.rounded_rectangle([40*s,34*s,300*s,86*s],radius=max(2,int(20*s)),outline=(90,105,98),width=2)
    d.text((62*s,48*s),"ARA 1519",font=font(int(26*s),True),fill=(238,246,242))
    d.text((w-250*s,48*s),"EN  PT  ES",font=font(int(24*s),True),fill=hexrgb(ACC))
    d.text((44*s,112*s),TITLE,font=font(int(46*s),True),fill=(238,246,242))
    hero(d,w*0.30,h*0.56,s,frac)
    x0=w*0.58
    for i,(label,value) in enumerate(STATS):
        y=210*s+i*118*s
        d.rounded_rectangle([x0,y,w-44*s,y+96*s],radius=int(20*s),fill=(24,32,38),outline=hexrgb(ACC),width=2)
        d.text((x0+24*s,y+14*s),label,font=font(int(21*s)),fill=(169,191,180))
        d.text((x0+24*s,y+42*s),value,font=font(int(36*s),True),fill=hexrgb(ACC))
    bw=(w-88*s)*frac
    d.rounded_rectangle([44*s,h-56*s,w-44*s,h-34*s],radius=max(2,int(8*s)),fill=(34,44,50))
    if bw>22*s: d.rounded_rectangle([44*s,h-56*s,44*s+bw,h-34*s],radius=max(2,int(8*s)),fill=hexrgb(ACC))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1200,750,0.78).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(720,450,0.08+0.07*i) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
    print("assets/print.png assets/demo.gif")
if __name__=="__main__": main()
