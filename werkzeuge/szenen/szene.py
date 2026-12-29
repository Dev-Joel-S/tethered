"""Baut .tscn-Dateien. Benutzt wird es zum Beispiel in sumpf.py, aufgerufen mit python3 werkzeuge/szenen/sumpf.py."""
import os
import re
W = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..")) + "/"
# Schiebt alles rechts einer Stelle weiter, damit in der Mitte Platz für Neues wird. Siehe sumpf.py.
SCHIEBEN = []
def S(x):
    return x + sum(um for ab, um in SCHIEBEN if x >= ab)
class Roh(str): pass
class Punkt(tuple):
    """Ein Punkt in P, der nicht geschoben wird."""
    def __new__(cls, *p): return super().__new__(cls, p)
def V(x,y): x=S(x); y=S(y); return Roh(f"Vector2({x:g}, {y:g})")
def V4(a,b,c,d): a,b,c,d=map(S,(a,b,c,d)); return Roh(f"Vector4({a:g}, {b:g}, {c:g}, {d:g})")
def F(h,a=1):
    h=h.lstrip('#'); r,g,b=(int(h[i:i+2],16)/255 for i in (0,2,4)); return Roh(f"Color({r:.4g}, {g:.4g}, {b:.4g}, {a:g})")
def R(*r): return Roh("Array[Rect2]([" + ", ".join(f"Rect2({a:g}, {b:g}, {c:g}, {d:g})" for a,b,c,d in r) + "])")
def P(*p): return Roh("PackedVector2Array(" + ", ".join(f"{v if isinstance(q, Punkt) else S(v):g}" for q in p for v in q) + ")")
class Szene:
    def __init__(s,name,**k):
        s.ext=[]; s.nodes=[]; s.namen={}; s.subs=[]
        s.wurzel=(name,k)
    def e(s,art,pfad):
        for i,(a,p) in enumerate(s.ext):
            if p==pfad: return Roh(f'ExtResource("{i+1}")')
        s.ext.append((art,pfad)); return Roh(f'ExtResource("{len(s.ext)}")')
    def t(s,n):
        p=f"assets/grafik/{n}.png"; assert os.path.exists(W+p),p
        return s.e("Texture2D","res://"+p)
    def groesse(s,n):
        from PIL import Image
        return Image.open(W+f"assets/grafik/{n}.png").size
    def name(s,n):
        if n.endswith("#"):
            k=n[:-1]; s.namen[k]=s.namen.get(k,0)+1; return f"{k}{s.namen[k]}"
        return n
    def n(s,name,typ=None,eltern="Welt",szene=None,extra="",**k):
        name=s.name(name)
        kopf=f'[node name="{name}"'+(f' type="{typ}"' if typ else '')+(f' parent="{eltern}"' if eltern else '')
        if szene: kopf+=f' instance={s.e("PackedScene","res://"+szene)}'
        s.nodes.append((kopf+extra+']',k)); return name
    def bild(s,name,tex,x,y,z=0,eltern="Welt",spiegel=False,tief=0,**k):
        """Sprite, unten mittig an (x, y)."""
        b,h=s.groesse(tex)
        if spiegel: k["flip_h"]=True
        return s.n(name,"Sprite2D",eltern,position=V(x,y),z_index=z,texture=s.t(tex),centered=False,offset=V(-(b//2),-h+tief),**k)
    def wert(s,v):
        if isinstance(v,Roh): return v
        if isinstance(v,bool): return "true" if v else "false"
        if isinstance(v,(int,float)): return f"{v:g}" if isinstance(v,float) else str(v)
        return '"'+str(v)+'"'
    def schreibe(s,pfad):
        name,k=s.wurzel
        basis=s.e("PackedScene","res://gebiete/gebiet.tscn")
        a=["[gd_scene format=3]",""]
        koerper=[f'[node name="{name}" instance={basis}]']+[f"{q} = {s.wert(v)}" for q,v in k.items()]+[""]
        for kopf,p in s.nodes:
            koerper.append(kopf); koerper+= [f"{q} = {s.wert(v)}" for q,v in p.items()]; koerper.append("")
        a+=[f'[ext_resource type="{t}" path="{p}" id="{i+1}"]' for i,(t,p) in enumerate(s.ext)]+[""]
        open(W+pfad,"w").write("\n".join(a+koerper))
        print(pfad,len(s.nodes),"Knoten")
