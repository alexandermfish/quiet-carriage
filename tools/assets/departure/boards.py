#!/usr/bin/env python3
"""SVG review boards. Crop plans are explicitly not native screenshots."""
import base64
import copy
import math
from pathlib import Path
import subprocess
import xml.etree.ElementTree as ET
from PIL import Image
from export import PACKET, ROOT, SVG


def element(tag,parent,**attrs):
    return ET.SubElement(parent,SVG+tag,{k.replace('_','-'):str(v) for k,v in attrs.items()})


def uri(path):
    return 'data:image/png;base64,'+base64.b64encode(path.read_bytes()).decode()


def save(root,path):
    path.parent.mkdir(parents=True,exist_ok=True)
    ET.ElementTree(root).write(path,encoding='utf-8',xml_declaration=True)
    subprocess.run(['rsvg-convert',str(path),'-o',str(path.with_suffix('.png'))],check=True)


def crop_plans():
    master=ET.parse(PACKET/'source/master.svg').getroot()
    train=ROOT/'assets/art/train-mechanical.png'
    tw,th=Image.open(train).size
    for name,travel in [('01-shed',14),('02-city',36),('03-outskirts',63),('04-wall-end',81),('05-fields',118)]:
        r=ET.Element(SVG+'svg',dict(width='2560',height='1440',viewBox='0 0 2560 1440'))
        element('rect',r,width=2560,height=1440,fill='#77bed4')
        for g in master:
            if g.tag!=SVG+'g':continue
            rate=8 if g.get('data-plane')=='far' else 49.28
            group=element('g',r,transform=f'translate({1280-(900+travel*rate)*.8} 1152) scale(.8)')
            group.append(copy.deepcopy(g))
        element('rect',r,x=0,y=1152,width=2560,height=288,fill='#929365')
        element('path',r,d='M0 1152 H2560',stroke='#37484a',stroke_width=5)
        scale=121/343
        x=math.floor((1600+396-2074*scale))*.8+6*math.sin(travel*math.tau/180)
        y=1152-594*scale*.8
        element('image',r,x=x,y=y,width=tw*scale*.8,height=th*scale*.8,href=uri(train))
        # Accurate UI occupied rectangles, not a replica of actual interactive UI.
        for x,y,w,h,label in [(20,1190,300,230,'Actual notebook footprint'),(2290,1373,250,47,'Arrival-board footprint')]:
            element('rect',r,x=x,y=y,width=w,height=h,fill='#f4efdf',stroke='#9c8558',stroke_width=2)
            element('text',r,x=x+12,y=y+28,font_size=14,fill='#242c30').text=label
        element('rect',r,x=20,y=20,width=1180,height=62,fill='#242c30')
        element('text',r,x=36,y=47,font_size=18,fill='#f4efdf').text=f'2560 × 1440 COMPOSITION PLAN · {name} · not native capture / not final art'
        element('text',r,x=36,y=70,font_size=13,fill='#f4efdf').text='Same registered master and actual train source. UI footprints only. Sky, ground and scenery remain layout colours.'
        save(r,PACKET/'crop-plans-1440'/f'{name}.svg')


def contact_sheet(paths,target,title,columns=5,thumb_width=500):
    row_height=620
    rows=(len(paths)+columns-1)//columns
    r=ET.Element(SVG+'svg',dict(width=str(columns*thumb_width+60),height=str(100+rows*row_height)))
    element('rect',r,width='100%',height='100%',fill='#ebe6d7')
    element('text',r,x=30,y=40,font_size=24,fill='#293b3f').text=title
    for i,p in enumerate(paths):
        x=30+(i%columns)*thumb_width;y=90+(i//columns)*row_height
        element('image',r,x=x,y=y,width=thumb_width-20,height=row_height-60,href=uri(p),preserveAspectRatio='xMidYMin meet')
        element('text',r,x=x,y=y+row_height-25,font_size=16,fill='#293b3f').text=p.stem
    save(r,target)


if __name__=='__main__':
    crop_plans()
