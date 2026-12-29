"""Baut gebiete/versunken.tscn. Das Wasser steht auf 200, die alte Straße liegt auf 342, der Platz auf 460.

Was in den Häusern fest ist, steht in PLAN in werkzeuge/versunken.py, damit Bild und Szene nie auseinanderlaufen.
"""
import sys
from szene import *
sys.path.insert(0, W + "werkzeuge")
from versunken import PLAN
B=200; W0=200; G=342; PLATZ=460; KINO=400; KANAL=404
UNTEN=560                       # so tief reicht das Wasser im Bild
WERK=PLAN["werk"]["ort"][0]; HALLE=PLAN["halle"]["ort"][0]; MARKT=434; STRASSE=8200; TREPPE=STRASSE+670
s=Szene("Versunken",musik="musik_versunken",musik_nach=14.0,raum=0,palette=Roh("PAL"),breite=9770,umgebungston="versunken_schleife",umgebung_db=-6.0,
        schritt_ton="schritt_stein",danach="gebirge",hereinlaufen=True,frei=True)
s.wurzel[1]["palette"]=s.e("Resource","res://daten/farben/versunken.tres")
H="Hintergrund"
s.n("Fern","Ebene",H,scroll_scale=V(.06,.2),textur=s.t("versunken/fern"),rolle=0)
s.n("Mitte","Ebene",H,scroll_scale=V(.2,.5),textur=s.t("versunken/mitte"),rolle=0)
s.n("Tiefe","Wasserwand",H,von=200.0,bis=10600.0)
s.n("TiefeFern","Ebene",H,scroll_scale=V(.3,1),textur=s.t("versunken/tiefe_fern"),rolle=0)
s.n("TiefeMitte","Ebene",H,scroll_scale=V(.55,1),textur=s.t("versunken/tiefe_mitte"),rolle=0)
s.n("Vorn","Ebene","Vordergrund",scroll_scale=V(1.3,1),textur=s.t("versunken/vorn"),rolle=0)
s.n("Schweben","Schwebeteilchen","Vordergrund",anzahl=20,drift=V(-3,-2),farbe=F("#f4fff4",.36))

# ---------------------------------------------------------------- Boden
prof=[(330,G+60),(420,G),(3180,G),(3250,366),(3330,424),(3410,PLATZ),(4360,PLATZ),(4430,434),(4486,KINO),(5080,KINO),(5170,372),(5260,G),(WERK+500,G),(WERK+590,384),(WERK+660,KANAL),
      (6650,KANAL),(6760,MARKT),(HALLE+1258,MARKT),(HALLE+1320,G+34),(STRASSE-26,G),(10400,G)]
SAND=dict(farbe=F("#b3ad88"),licht=F("#e4dcb6"))
s.n("Boden","Boden",z_index=-6,profil=P(*prof),tiefe=300,kante=0,saat=71,**SAND)
s.n("Ufer","Boden",z_index=14,profil=P((-120,B),(338,B),(352,204),(516,350),(700,560)),tiefe=300,kante=1,saat=72,farbe=F("#6d7a5c"),licht=F("#a9b878"))

def wasser(name,von,bis,oben=W0,**k):
    s.n(name,"Wasser",position=V(von,oben),z_index=13,groesse=V(bis-von,UNTEN-oben),farbe=F(k.pop("farbe","#2f8fb0")),klar=k.pop("klar",.36),unruhe=k.pop("unruhe",1.0),watbar=True,tief=True,blau=True,**k)
wasser("Meer1",340,WERK+7,einzug=V(0,7))
wasser("Meer2",WERK+457,TREPPE+200,einzug=V(7,0))

# ---------------------------------------------------------------- Häuser
TRAUFE=14.0                     # reicht bis ins Wasser, sonst findet er vom Wasser aus keinen Halt
def dach(x,b,art):
    """Worauf man auf einem Dach steht. x ist die linke Kante des Bildes, das Bild ist 194 hoch und steht auf G + 2."""
    o=G+2-194
    if art=="giebel":
        s.n("Dach#","Dach",position=V(x,o),linie=P((-1,38),(b/2,1),(b/2,1),(b+1,38)),dicke=TRAUFE)
        # Unter dem Giebel ist zu, sonst tauchte er mitten im Haus auf und säße fest.
        s.n("Dach#","Dach",position=V(x,o),linie=P((3,38),(b-3,38)),dicke=TRAUFE)
    else:
        s.n("Dach#","Dach",position=V(x,o),linie=P((-1,37),(b+1,37)),dicke=TRAUFE)
        s.n("Dach#","Dach",position=V(x,o),linie=P((13,7),(b-13,7)),dicke=30.0)
def haus(n,x,art="walm",spiegel=False,z=-2):
    b,h=s.groesse(f"versunken/{n}")
    s.bild("Haus#",f"versunken/{n}",x+b//2,G+2,z,spiegel=spiegel)
    if art: dach(x,b,art)
    return x+b
def ding(n,x,y=G+2,z=-3,**k): return s.bild(n.capitalize().rstrip("0123456789_")+"#",f"versunken/{n}",x,y,z,**k)
def bohle(x,y,morsch=False):
    if morsch: s.n("Bohle#","Bruch",position=V(x,y),z_index=3,textur=s.t("versunken/bohle_morsch"),breite=84.0,haelt=1.1,ueberstand=1.0,tiefe=30.0,ton="holz_splittern")
    else: s.n("Bohle#","Hindernis",position=V(x,y+13),z_index=3,textur=s.t("versunken/bohle"),formen=R((-60,-12,120,5)),einweg=True)

def fest(name,x,y,*formen): s.n(name,"Hindernis",position=V(x,y),formen=R(*formen),tonung=F("#ffffff",0))

def bett(nr,x,y):
    s.n(f"Bett{nr}","Schlafplatz",position=V(x,y),polster=5,breite=32,tuer_offen=-14,tuer_zu=-5)
    s.bild("Tuer","versunken/decke",-14,1,-1,eltern=f"Welt/Bett{nr}")
    s.bild(f"Lager{nr}","versunken/lager",x,y+1,-1,flip_h=True)

def aufriss(name,raum=None,z=12,zeile=None):
    """Ein Haus, in das man hineinkommt: innen das Bild, vorn die Wand, die aufgeht, dazwischen, was fest ist."""
    p=PLAN[name]; (x,y),(b,h)=p["ort"],p["gross"]; N=name.capitalize()
    s.n(N+"Innen","Sprite2D",position=V(x,y),z_index=-3,texture=s.t(f"versunken/{name}_innen"),centered=False)
    raum=raum or (x+6,y,b-12,h)
    teil=dict(region_enabled=True,region_rect=Roh(f"Rect2(0, 0, {b}, {zeile})")) if zeile else {}
    s.n(N+"Vorn","Vorderwand",position=V(x,y),z_index=z,texture=s.t(f"versunken/{name}_vorn"),centered=False,raum=Roh("Rect2(%g, %g, %g, %g)"%raum),**teil)
    if zeile: s.n(N+"Unten","Sprite2D",position=V(x,y+zeile),z_index=-2,texture=s.t(f"versunken/{name}_vorn"),centered=False,region_enabled=True,region_rect=Roh(f"Rect2(0, {zeile}, {b}, {h-zeile})"))
    fest(N+"Fest",x,y,*p["fest"])
    return x,y

# Die ersten Dächer. Sie sehen aus wie zu Hause.
haus("haus2",610,"giebel"); haus("haus1",772); haus("haus3",968); haus("haus4",1266,"giebel")
bohle(749,186); bohle(941,186,True)
s.n("Holz1","Treibholz",position=V(1150,W0),z_index=4,bilder=Roh("Array[Texture2D]([%s, %s, %s])"%tuple(s.t(f"versunken/treibholz{i}") for i in (1,2,3))),weg=330.0,tempo=9.0,pause=26.0)

# Der trockene Dachboden
x,y=aufriss("dachboden",raum=(1530,104,146,74),zeile=81)
s.n("Aufstieg1","Leiter",position=V(x-6,214),z_index=1,hoehe=110.0,richtung=1.0,textur=s.t("haeuser/sprosse"))
s.n("Ziegel","Bruch",position=V(x+73,y+6),z_index=13,textur=s.t("versunken/ziegel_morsch"),breite=42.0,haelt=.7,ueberstand=2.0,tiefe=62.0,ton="holz_splittern")
s.n("DachbodenDielen","Tritt",position=V(x+75,y+74),breite=130.0,ton="schritt_holz")
s.n("RaumDachboden","Klangraum",position=V(x,y),bereich=Roh("Rect2(0, 6, 150, 72)"),raum=3)
bett(1,x+84,y+74)

# Die Straße, die man nur von oben kennt
haus("haus5",1748); haus("haus6",1950)
bohle(1927,186)
for i,xx in enumerate((560,740,942,1200,1438,1720,1930,2470)): ding("laterne",xx,z=-4)
for xx,sp in ((1218,False),(1456,True),(2010,False)): ding("bank",xx,z=-1,spiegel=sp)
ding("stand",2560,z=-1)

# Das Tor. Darüber kommt man nicht.
TOR=2150
s.bild("Tor","versunken/tor",TOR+78,G+2,-2)
fest("TorFest",TOR,G+2-290,(0,14,156,230))
for xx in range(TOR+6,TOR+156,20): s.bild("Gitterzahn#","versunken/fallgitter",xx,G+2-34,4)
haus("haus2",2370,"giebel",True)

# ---------------------------------------------------------------- Das Amt
ax,ay=aufriss("amt")
for xx,yy,b in ((ax+268,ay+136,90),(ax+20,ay+136,70)): s.n("Luft#","Luftblase",position=V(xx,yy),groesse=V(b,17))
s.n("AmtDielen","Tritt",position=V(ax+230,ay+60),breite=400.0,ton="schritt_holz")
s.n("RaumAmt","Klangraum",position=V(ax,ay),bereich=Roh("Rect2(0, 0, 460, 100)"),raum=3)
bett(2,ax+150,ay+60)

# ---------------------------------------------------------------- Der Platz
s.bild("Saeule","versunken/saeule",3420,PLATZ+2,-1)
fest("SaeuleFest",3420,PLATZ+2,(-30,-274,60,15))
s.bild("Standbild","versunken/standbild",3650,PLATZ+2,-1)
fest("StandbildFest",3650,PLATZ+2,(-22,-276,44,15))
s.bild("Uhrturm","versunken/uhrturm",3880,PLATZ+2,-1)
fest("UhrturmFest",3880,PLATZ+2,(-37,-276,74,15))
s.bild("Brunnen","versunken/brunnen",4130,PLATZ+3,-1)
ding("bank",4270,PLATZ+3,-1); ding("bank",3540,PLATZ+3,-1); ding("bank",3760,PLATZ+3,-1,spiegel=True)
for xx in (3480,3710,3960,4210,4330): ding("laterne",xx,PLATZ+3,-4)
for n,xx in (("kiste",3850),("boje",3868),("kanister",3894),("boje",3910)):
    s.n("Wurf#","Wurfding",position=V(xx,PLATZ-274-3),z_index=6,textur=s.t(f"versunken/{n}"),ton="holz_schlag",weite=230.0,schwimmt=True)
s.n("Fisch","LangerFisch","Figuren",z_index=2,wo=Roh("Rect2(3230, 214, 1250, 232)"),schutz=R((4060,396,140,66),(3520,436,48,26),(3738,436,48,26),(4248,436,48,26)))
s.n("Holz2","Treibholz",position=V(3990,W0),z_index=4,bilder=Roh("Array[Texture2D]([%s, %s, %s])"%tuple(s.t(f"versunken/treibholz{i}") for i in (2,3,1))),weg=460.0,tempo=12.0,pause=19.0)

# ---------------------------------------------------------------- Das Lichtspielhaus
kx,ky=aufriss("kino")
s.n("LuftKino","Luftblase",position=V(kx+10,ky+92),groesse=V(140,74),luke=V(50,90))
s.n("KinoDielen","Tritt",position=V(kx+80,ky+160),breite=140.0,ton="schritt_holz")
s.n("RaumKino","Klangraum",position=V(kx+10,ky+92),bereich=Roh("Rect2(0, 0, 140, 70)"),raum=3)
bett(3,kx+34,ky+160)
s.n("SchwarmSaal","Schwarm",position=V(kx+210,ky+126),z_index=3,anzahl=12,heim=Roh("Rect2(-40, -22, 90, 60)"),farbe=F("#cfe6dc"))
s.n("Lichtspiel","Lichtspiel",z_index=1,loch=V(kx+158,ky+122),leinwand=Roh(f"Rect2({kx+330}, {ky+118}, 130, 118)"),schwarm=Roh('NodePath("../SchwarmSaal")'),hoehle=V(kx+476,ky+249),
    flucht=P((kx+516,ky+244),(kx+516,ky+118),(kx+620,ky+118),(kx+780,ky+230)))

# ---------------------------------------------------------------- Das Wasserwerk
wx,wy=aufriss("werk")
for n,(a,b),hoch in (("SchachtA",(7,157),200),("SchachtB",(157,307),296),("SchachtC",(307,457),296)): wasser(n,wx+a,wx+b,hoch,einzug=V(7,7),unruhe=.6)
s.n("Wasserwerk","Wasserwerk",z_index=2,schaechte=Roh('Array[NodePath]([NodePath("../SchachtA"), NodePath("../SchachtB"), NodePath("../SchachtC")])'),
    voll=Roh("PackedFloat32Array(200, 120, 96)"),leer=Roh("PackedFloat32Array(296, 296, 296)"),raeder=P((wx+42,wy+140),(wx+280,wy+60)),bild_rad=s.t("versunken/rad"),bild_fuss=s.t("versunken/radfuss"))
s.n("RaumWerk","Klangraum",position=V(wx,wy),bereich=Roh("Rect2(0, 0, 464, 324)"),raum=4)

# ---------------------------------------------------------------- Der Kanal: oben zieht es zurück, unten voran
for i,px in enumerate((6010,6230,6450)):
    s.bild("Bogen#","versunken/bogen",px,KANAL+2,-1)
    fest("BogenFest#",px,KANAL+2,(-24,-254,48,200))
STROM=[(5830,5916),(6040,6136),(6260,6356),(6480,6780)]
for a,b in STROM: s.n("Strom#","Stroemung",position=V(a,W0),z_index=3,groesse=V(b-a,86),kraft=-96.0)
s.n("Gegenstrom","Stroemung",position=V(5800,300),z_index=3,groesse=V(900,104),kraft=46.0)

# ---------------------------------------------------------------- Die Markthalle. Man kommt nur unten durch, und da ist er nicht allein
hx,hy=PLAN["halle"]["ort"]
s.n("Strom#","Stroemung",position=V(6780,W0),z_index=3,groesse=V(HALLE+1244-6780,18),kraft=-120.0)
s.n("HalleInnen","Sprite2D",position=V(hx,hy),z_index=-4,texture=s.t("versunken/halle_innen"),centered=False)
s.n("HalleVorn","Sprite2D",position=V(hx,hy),z_index=1,texture=s.t("versunken/halle_vorn"),centered=False)
fest("HalleFest",hx,hy,*PLAN["halle"]["fest"])
LUFT=[hx+l for l in PLAN["halle"]["luft"]]
for l in LUFT: s.n("Luft#","Luftblase",position=V(l-48,hy+60),groesse=V(96,18))
STAENDE=(HALLE+232,HALLE+400,HALLE+782,HALLE+960)
for i,xx in enumerate(STAENDE): ding("stand",xx,MARKT+2,-1,spiegel=i%2==1)
schutz=[(l-48,hy+60,96,60) for l in LUFT]+[(xx-36,MARKT-46,72,48) for xx in STAENDE]
s.n("Fisch2","LangerFisch","Figuren",position=V(HALLE+700,MARKT-40),z_index=2,wo=Roh(f"Rect2({HALLE+16}, {hy+74}, 1208, {MARKT-hy-80})"),schutz=R(*schutz))
for i,a in enumerate((0.0,.5)): s.n("Zug#","Schwarm",position=V(LUFT[0],318),z_index=3,anzahl=44,heim=Roh("Rect2(-42, -20, 84, 40)"),zieht=float(LUFT[2]-LUFT[0]),reisetempo=46.0,anfang=a,scheu=9.0,farbe=F("#e6f2dc"))
bett(5,5742,84)

# ---------------------------------------------------------------- Seine Straße
haus("haus2",STRASSE,"giebel"); ding("bank",STRASSE+146,z=-1); ding("laterne",STRASSE+182,z=-4)
HEIM=STRASSE+206
s.n("HeimInnen","Sprite2D",position=V(HEIM,G+2-194),z_index=-3,texture=s.t("versunken/heim_innen"),centered=False)
s.n("HeimVorn","Vorderwand",position=V(HEIM,G+2-194),z_index=-2,texture=s.t("versunken/heim"),centered=False,raum=Roh(f"Rect2({HEIM+2}, {G-76}, 116, 80)"))
dach(HEIM,120,"giebel")
s.bild("Schluessel","versunken/schluessel",HEIM+37,G+2-194+167,-1)
haus("haus3",HEIM+126); ding("laterne",HEIM+312,z=-4)

# Die Treppe. Oben ist zu.
OBEN=TREPPE+258; T=G-172
s.n("Treppe","Dach",position=V(TREPPE,G),linie=P((0,0),(258,-172),(258,-172),(1080,-172)),dicke=12.0)
s.n("TreppeBild","Sprite2D",position=V(TREPPE,G),z_index=-3,texture=s.t("versunken/treppe"),centered=False,offset=V(-16,-208))
s.n("Terrasse","Sprite2D",position=V(OBEN,T),z_index=-3,texture=s.t("versunken/terrasse"),centered=False,offset=V(0,-40))
s.n("Gitter","Hindernis",position=V(OBEN+16,T),formen=R((-3,-64,6,64)),tonung=F("#ffffff",0))
s.n("Bild","Sprite2D","Welt/Gitter",position=V(-4,0),z_index=4,texture=s.t("versunken/gitter"),centered=False,offset=V(0,-46))
s.bild("BankOben","versunken/bank_oben",OBEN+380,T,-1)
bett(4,OBEN+240,T)

# ---------------------------------------------------------------- Was unten lebt
for i,(xx,yy,n) in enumerate(((620,G,26),(1010,G,18),(1320,G,30),(1860,G,22),(2440,G,30),(2620,G,18),(3560,PLATZ,34),(4040,PLATZ,26),(5150,KINO-12,24),(5900,KANAL-6,26),(6130,KANAL,20),(6560,KANAL,30),(STRASSE+130,G,20),(STRASSE+610,G,22),(HALLE+500,MARKT,24),(HALLE+1080,MARKT,30))):
    s.n("Tang#","Tang",position=V(xx,yy+2),z_index=2,anzahl=n//3,breite=float(n*3),hoehe=float(34+(i*17)%40),farbe=F(("#5d9a7c","#4b8a72","#79b48c")[i%3]))
def schwarm(x,y,b,h,n,**k): s.n("Schwarm#","Schwarm",position=V(x,y),z_index=2,anzahl=n,heim=Roh(f"Rect2({-b/2:g}, {-h/2:g}, {b}, {h})"),**k)
schwarm(860,280,170,60,22); schwarm(1430,300,150,50,20); schwarm(TOR-60,316,220,30,26); schwarm(2560,280,170,70,20); schwarm(3560,330,260,110,28); schwarm(4060,320,220,100,24); schwarm(4300,340,200,90,20)
schwarm(6130,372,160,40,18); schwarm(STRASSE+130,290,160,60,18); schwarm(STRASSE+590,280,120,60,16)

# ---------------------------------------------------------------- Kleinigkeiten
def klein(name,tex,bilder,x,y,z=4,**k):
    b,h=s.groesse(tex); b//=bilder
    s.n(name,"Kleinigkeit",position=V(x,y),z_index=z,texture=s.t(tex),centered=False,offset=V(-(b//2),-h),hframes=bilder,**k)
klein("Moewe1","versunken/moewe",16,884,158,weite=46.0,tempo=13.0,weg=V(96,-84),ton="moewe",ton_db=-20.0,bleibt=True,fern=300.0)
klein("Fahne","versunken/fahne",10,1118,158,2,anlass=2,weite=12.0,tempo=9.0,ton="knarren_brett",ton_db=-20.0,ton_hoehe=1.7)
klein("Krake","versunken/krake",9,2470,G+2,2,weite=32.0,tempo=12.0,bleibt=True)
klein("Moewe2","versunken/moewe",16,2042,158,weite=40.0,tempo=13.0,weg=V(90,-90),ton="moewe",ton_db=-22.0,ton_hoehe=1.1,bleibt=True,fern=300.0)
klein("Krebs1","versunken/krebs",10,2246,G+2,weite=30.0,tempo=12.0,weg=V(34,0),mit_ihm=True)
klein("Muschel1","versunken/muschel",8,2616,G+2,weite=30.0,tempo=9.0,ton="stein",ton_db=-30.0,ton_hoehe=1.6,bleibt=True)
klein("Blume1","versunken/blume",8,2884,G+2,weite=26.0,tempo=14.0,bleibt=True)
klein("Qualle1","versunken/qualle",12,3560,290,3,weite=60.0,tempo=9.0,schleife=True,stelle=V(0,-60))
klein("Blume2","versunken/blume",8,4852,KINO+2,weite=26.0,tempo=14.0,bleibt=True)
klein("Krebs2","versunken/krebs",10,6100,KANAL+2,weite=30.0,tempo=12.0,weg=V(34,0),mit_ihm=True)
klein("Seepferd","versunken/seepferd",10,HALLE+1120,MARKT-6,3,weite=30.0,tempo=8.0,weg=V(12,-4))
klein("Muschel2","versunken/muschel",8,HEIM+92,G+2,weite=30.0,tempo=9.0,ton="stein",ton_db=-30.0,ton_hoehe=1.6,bleibt=True)
klein("Moewe3","versunken/moewe",16,OBEN+620,T,weite=44.0,tempo=13.0,weg=V(100,-80),ton="moewe",ton_db=-20.0,bleibt=True,fern=300.0)
s.n("Meeresleuchten","Meeresleuchten",z_index=12)

s.n("Hauptperson",None,"Figuren",extra=' index="0"',position=V(16,B))
s.n("Kamera",None,".",extra=' index="5"',grenze_unten=530.0)
s.n("Tageslauf","Tageslauf",".",erster_platz=Roh('NodePath("../Welt/Bett1")'),szenenname="versunken",tempo=.35)
s.n("Ablauf","Versunken",".",zimmer=Roh(f"Rect2({HEIM+2}, {G-76}, 116, 80)"))
s.schreibe("gebiete/versunken.tscn")
