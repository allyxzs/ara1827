#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#e2e8f0"; ACCENT2 = "#38bdf8"; HERO = "gondola"
STATS = [('709.20', 'TOTAL · 2 PEOPLE · 4 DAYS'), ('88.65', 'PER PERSON / DAY'), ('28 h', 'SKI HOURS'), ('10%', 'PASS DISCOUNT')]
def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans%s.ttf" % ("-Bold" if bold else "")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2], 16) for i in (1, 3, 5))
def rr(d, box, r, **kw): d.rounded_rectangle(box, r, **kw)

def hero(d, t):
    A, B = hx(ACCENT), hx(ACCENT2)
    if HERO == "gondola":
        d.polygon([(70,640),(330,300),(520,640)], fill=(30,45,75,255))
        d.polygon([(330,300),(285,365),(375,365)], fill=(235,242,255,255))
        d.polygon([(380,640),(560,380),(680,640)], fill=(22,36,62,255))
        d.line([(90,560),(640,240)], fill=A+(255,), width=5)
        d.line([(90,585),(640,265)], fill=(255,255,255,90), width=3)
        for i in range(3):
            f = (i/3 + t*0.12) % 1.0
            x, y = 90+550*f, 560-320*f
            d.line([(x,y),(x,y+34)], fill=(255,255,255,220), width=4)
            rr(d,[x-42,y+34,x+42,y+104],14,fill=B+(235,),outline=(255,255,255,255),width=3)
            rr(d,[x-30,y+46,x+30,y+78],8,fill=(8,16,30,255))
        for x,y in [(90,560),(640,240)]:
            d.ellipse([x-13,y-13,x+13,y+13],fill=A+(255,),outline=(255,255,255,255),width=3)
    elif HERO == "umbrella":
        sx, sy = 170+420*t, 300-150*math.sin(math.pi*t)
        d.ellipse([sx-46,sy-46,sx+46,sy+46],fill=A+(255,))
        d.arc([90,150,650,560],180,360,fill=(255,255,255,70),width=3)
        d.rectangle([60,520,680,640],fill=(240,214,150,255))
        for i,x in enumerate([170,340,510]):
            col = [A,B,(56,189,248)][i]
            d.pieslice([x-95,400,x+95,560],180,360,fill=col+(255,))
            d.line([(x,478),(x+16,600)],fill=(90,60,30,255),width=7)
            d.ellipse([x-52,585,x+70,612],fill=(120,90,50,90))
        for r in range(3):
            pts=[(60+i*8, 648+r*0+14*math.sin(i/5+t*7+r)) for i in range(78)]
            d.line(pts,fill=B+(200,),width=6)
    elif HERO == "stubs":
        labels=["MUSEUM","TOWER","CRUISE","ZOO","PALACE"]
        for i,lab in enumerate(labels):
            x=86+i*118; y=300+int(14*math.sin(t*6+i))
            col=A if i%2==0 else B
            rr(d,[x,y,x+104,y+250],16,fill=(16,24,44,255),outline=col+(255,),width=3)
            d.line([(x+8,y+180),(x+96,y+180)],fill=(255,255,255,120),width=3)
            for k in range(6):
                d.ellipse([x+12+k*15,y+176,x+19+k*15,y+183],fill=(7,11,20,255))
            d.ellipse([x+27,y+34,x+77,y+84],fill=col+(255,))
            d.text((x+52,y+118),lab,font=font(15,True),fill=(235,244,255),anchor="ma")
            d.text((x+52,y+205),str(38-i*5),font=font(30,True),fill=col,anchor="ma")
    else:  # floorplan
        rooms=[(90,260,300,430,"A"),(316,260,520,430,"B"),(536,260,660,430,"C"),
               (90,446,240,620,"D"),(256,446,470,620,"E"),(486,446,660,620,"F")]
        for i,(x0,y0,x1,y1,lab) in enumerate(rooms):
            col=A if i==int(t*6)%6 else (255,255,255)
            rr(d,[x0,y0,x1,y1],10,fill=(A+(70,) if i==int(t*6)%6 else (255,255,255,18)),
               outline=col+(255,) if i==int(t*6)%6 else (255,255,255,90),width=3)
            d.text(((x0+x1)//2,(y0+y1)//2-16),lab,font=font(34,True),fill=(240,246,255),anchor="ma")
            d.rectangle([(x0+x1)//2-26,y1-34,(x0+x1)//2+26,y1-8],fill=B+(200,))

def frame(t=0.0):
    W,H=1200,750
    img=Image.new("RGB",(W,H),(7,11,20)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=(7+6*y//H,11+9*y//H,20+14*y//H))
    d.ellipse([-200,-240,430,330],fill=hx(ACCENT)+(52,))
    d.ellipse([830,430,1380,920],fill=hx(ACCENT2)+(42,))
    rr(d,[48,34,640,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,48),"ARA 1827 · Ski Trip Transport Planner",font=font(25,True),fill=(238,244,255))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=918+i*76
        rr(d,[x,34,x+64,92],28,fill=hx(ACCENT)+(255,) if i==0 else (255,255,255,20))
        d.text((x+32,50),lab,font=font(20,True),fill=(10,15,26) if i==0 else (220,235,250),anchor="ma")
    d.text((52,116),"Gondola line · transfer, pass & gear",font=font(30,True),fill=(240,248,255))
    rr(d,[48,176,712,700],32,fill=(255,255,255,14),outline=(255,255,255,48),width=2)
    hero(d,t)
    for i,(val,lab) in enumerate(STATS):
        y=196+i*126
        rr(d,[744,y,1152,y+108],24,fill=(255,255,255,16),outline=(255,255,255,42))
        d.text((772,y+14),val,font=font(44,True),fill=hx(ACCENT))
        d.text((772,y+68),lab,font=font(19),fill=(169,186,214))
    return img

if __name__ == "__main__":
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(i/11) for i in range(12)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,
                   append_images=frames[1:],duration=140,loop=0)
    print("assets ok")
