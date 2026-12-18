#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, offline)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = "#fdba74"; ACC2 = "#fb923c"; N = 1451; NAME = "Jupiter Moons Tracker"
def font(sz):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p, sz)
    return ImageFont.load_default()
def hexrgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def frame(t):
    img = Image.new("RGB",(1200,750),(7,9,15)); d = ImageDraw.Draw(img,"RGBA")
    for i in range(90):
        x,y = (i*137)%1200,(i*89)%750; d.ellipse([x,y,x+2,y+2],fill=(255,255,255,90))
    d.rounded_rectangle([40,36,1160,714],28,fill=(255,255,255,14),outline=(255,255,255,40))
    d.text((70,64),f"ARA {N}",font=font(30),fill=hexrgb(ACC))
    d.text((70,104),NAME,font=font(52),fill=(238,242,247))
    d.rounded_rectangle([880,64,1130,116],26,fill=(255,255,255,20))
    d.text((906,78),"EN  PT  ES",font=font(26),fill=(226,232,240))
    cx,cy = 600,420
    if N==1450:
        d.ellipse([90,270,390,570],fill=hexrgb(ACC)); d.ellipse([120,300,360,540],fill=(249,115,22))
        d.ellipse([300,300,980,540],outline=hexrgb(ACC),width=2)
        ang = t*2*math.pi; x,y = cx+40+math.cos(ang)*330, cy+math.sin(ang)*118
        d.ellipse([x-16,y-16,x+16,y+16],fill=(214,211,209))
    elif N==1451:
        d.line([90,cy,1110,cy],fill=hexrgb(ACC),width=2)
        d.ellipse([cx-95,cy-95,cx+95,cy+95],fill=(232,207,168))
        for j in range(-2,3): d.line([cx-90,cy+j*34,cx+90,cy+j*34],fill=(196,127,74),width=10)
        for k,(rad,per) in enumerate([(150,1.77),(240,3.55),(350,7.15),(480,16.69)]):
            ang = t*2*math.pi*3/per + k*1.7; x = cx+math.sin(ang)*rad
            d.ellipse([x-13,cy-13,x+13,cy+13],fill=hexrgb(ACC))
    elif N==1452:
        tilt = abs(math.sin(t*2*math.pi)); ry = 30+150*tilt
        d.ellipse([cx-330,cy-ry,cx+330,cy+ry],outline=hexrgb(ACC),width=34)
        d.ellipse([cx-120,cy-120,cx+120,cy+120],fill=hexrgb(ACC))
        d.ellipse([cx-330,cy-ry,cx+330,cy+ry],outline=(255,255,255,70),width=3)
    else:
        d.ellipse([300,290,560,550],fill=hexrgb(ACC)); d.ellipse([700,310,920,530],fill=hexrgb(ACC2))
        a1 = math.radians(97.8); d.line([430-math.sin(a1)*190,420-math.cos(a1)*190,430+math.sin(a1)*190,420+math.cos(a1)*190],fill=(255,255,255),width=3)
        a2 = math.radians(28.3); d.line([810-math.sin(a2)*160,420-math.cos(a2)*160,810+math.sin(a2)*160,420+math.cos(a2)*160],fill=(255,255,255),width=3)
        x = 300+t*620; d.ellipse([x-10,240,x+10,260],fill=(255,255,255))
    for i in range(3):
        x = 70+i*360; d.rounded_rectangle([x,620,x+330,690],16,fill=(0,0,0,90),outline=(255,255,255,30))
        d.rectangle([x+22,648,x+22+int(240*((t+i/3)%1)),662],fill=hexrgb(ACC))
    return img
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(i/24) for i in range(24)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=90,loop=0)
print("assets ok")
