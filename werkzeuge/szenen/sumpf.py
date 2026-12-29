"""Baut gebiete/sumpf.tscn. Alle Stellen stehen in alten Maßen: Ab 3440 kommt die Floßfahrt dazwischen, ab 4860 die
Stege mit den Lücken. Was in diesen beiden Strecken liegt, steht unten zwischen neu(True) und neu(False)."""
import szene
from szene import *
FLOSS, PLATZ, PLANKEN = 1200, 110, 900
ALT = [(3440, FLOSS), (4860, PLATZ + PLANKEN)]
def neu(an): szene.SCHIEBEN[:] = [] if an else ALT
neu(False)
B=200; W0=202   # Land und Wasserspiegel
s=Szene("Sumpf",musik="musik_sumpf",musik_nach=10.0,raum=0,palette=Roh("PAL"),breite=7300+FLOSS+PLATZ+PLANKEN,umgebungston="sumpf_schleife",umgebung_db=-6.0,
        schritt_ton="schritt_gras",danach="versunken",hereinlaufen=True,frei=True)
s.wurzel[1]["palette"]=s.e("Resource","res://daten/farben/sumpf.tres")
H="Hintergrund"
s.n("Fern","Ebene",H,scroll_scale=V(.08,.2),textur=s.t("sumpf/fern"),rolle=0)
s.n("Dunst1","Nebel",H,dichte=.4,tiefe=.1,beginn=.42,voll=.8,ueberall=.06)
def riesen(gruppe,bild,wo,y,z=0):
    s.n(gruppe,"Node2D",H)
    for x in wo: s.n("Riese#","Sprite2D",f"{H}/{gruppe}",position=V(x,y),texture=s.t(bild),hframes=10,centered=False,visible=False,offset=V(-(s.groesse(bild)[0]//20),-s.groesse(bild)[1]))
riesen("Riesen3","sumpf/riese3",(-190,-96,40,150,236),205)
s.n("Mitte","Ebene",H,scroll_scale=V(.24,.42),textur=s.t("sumpf/mitte"),rolle=0)
riesen("Riesen2","sumpf/riese2",(-250,116),211)
s.n("Dunst2","Nebel",H,dichte=.36,tiefe=.26,beginn=.5,voll=.86,ueberall=.03)
s.n("Nah","Ebene",H,scroll_scale=V(.52,.74),textur=s.t("sumpf/nah"),rolle=0)
riesen("Riesen1","sumpf/riese1",(-70,),236)
s.n("Dunst3","Nebel",H,dichte=.3,tiefe=.5,beginn=.56,voll=.9,ueberall=.0)
s.n("Vorn","Ebene","Vordergrund",scroll_scale=V(1.32,1.1),textur=s.t("sumpf/vorn"),rolle=4)
s.n("Schweben","Schwebeteilchen","Vordergrund",anzahl=22,drift=V(-4,-1.5),farbe=F("#e6f0c0",.42))

# ---------------------------------------------------------------- Boden
# Die neuen Strecken in echten Maßen: Ein Punkt wird nicht geschoben.
# Flach genug, dass er auch schwimmend an beiden Ufern herauskommt.
neue_mitte=[Punkt(3486,B),Punkt(3500,209),Punkt(3544,226),Punkt(3600,244),Punkt(4440,244),Punkt(4500,226),Punkt(4548,209),Punkt(4562,B)]
neue_stege=[Punkt(6066+PLATZ,B),Punkt(6078+PLATZ,206),Punkt(6098+PLATZ,228),Punkt(6130+PLATZ,240),Punkt(6896+PLATZ,240),Punkt(6926+PLATZ,222),Punkt(6942+PLATZ,206),Punkt(6954+PLATZ,B)]
prof=[(-120,B),(214,B),(226,206),(236,210),(318,211),(330,206),(342,B),(770,B),(850,199),(900,B),(912,206),(926,213)]
def insel(x,b,hoch=B-1):            # ein Bult, an beiden Seiten kann man hinauswaten
    h=b/2; prof.extend([(x-h-14,213),(x-h-5,206),(x-h,hoch),(x+h,hoch),(x+h+5,206),(x+h+14,213)])
insel(1092,60); insel(1352,50); insel(1610,64)
prof+= [(1846,213),(1858,206),(1870,B),(1958,B),(1970,206),(1982,214),(2640,214),(2652,206),(2664,B),(3130,B),(3142,206),(3156,212),(3330,212),(3342,206),(3354,B),*neue_mitte,(3530,B),(3542,206),(3556,213)]
insel(3700,52); insel(3950,46); insel(4180,54); insel(4430,50)
prof+= [(4650,213),(4662,206),(4676,B),(4856,B),*neue_stege,(4900,B),(4912,206),(4930,220),(4980,226),(5050,240),(6290,240),(6350,226),(6390,220),(6406,206),(6420,B),(6830,B),(6842,206),(6854,212),(7100,212),(7112,206),(7124,B),(7500,B)]
s.n("Boden","Boden",z_index=-6,profil=P(*prof),tiefe=300,kante=1,saat=61,farbe=F("#33463a"),licht=F("#74a05a"))

def wasser(name,von,bis,tief=False,**k):
    s.n(name,"Wasser",position=V(von,W0),z_index=13,groesse=V(bis-von,(46 if tief else 14)),farbe=F(k.pop("farbe","#2c6a5c")),spiegelung=k.pop("sp",.46),
        klar=k.pop("klar",.62),unruhe=.8,ufer=k.pop("ufer",.7),watbar=True,**({"tief":True} if tief else {}))
wasser("Pfuetze",222,334)
wasser("Furt",906,1864)
wasser("Unterwasser",1966,2656)
wasser("Teich",3138,3346)
wasser("Dunkelwasser",3538,4668,farbe="#1f5650")
wasser("Tiefe",4906,6412,tief=True,farbe="#1c5a5c",klar=.5,sp=.5,ufer=.5)
wasser("Rand",6838,7116,farbe="#2f6f74")

# ---------------------------------------------------------------- Bäume und Steine
for x,n,fl in ((120,1,0),(470,2,1),(742,3,0),(1360,3,1),(1905,2,0),(2690,1,1),(3440,2,0),(3620,1,0),(3780,2,1),(3870,3,0),(4040,1,1),(4110,2,0),(4300,1,0),(4350,2,1),(4520,1,0),(4600,2,0),(4740,1,1),(4860,3,0),(6510,2,1),(6790,3,0)):
    dunkel=3560<x<4700
    s.bild("Baum#",f"sumpf/baum{n}",x,B+4,-7 if not dunkel else -8,spiegel=bool(fl),**({"modulate":F("#b8c8b8")} if dunkel else {}))
for x,n in ((70,"stein4"),(640,"stein2"),(815,"stein1"),(2720,"stein2"),(3480,"stein4"),(4800,"stein1"),(6490,"stein3"),(6670,"stein4")):
    s.bild("Stein#",f"sumpf/{n}",x,B+3,-5,spiegel=x%3==0)
# Echte Steine im Wasser. Darauf kann man stehen.
for x,n,b in ((1010,"stein1",26),(1500,"stein3",32),(1740,"stein1",26),(4060,"stein3",32),(4545,"stein1",26)):
    h=s.groesse(f"sumpf/{n}")[1]
    s.n("Fels#","Hindernis",position=V(x,214),z_index=1,textur=s.t(f"sumpf/{n}"),formen=R((-b,-h+3,2*b,5)),einweg=True)
for x,n in ((1092,"bult1"),(1352,"bult2"),(1610,"bult1"),(3700,"bult1"),(3950,"bult2"),(4180,"bult1"),(4430,"bult2")):
    s.bild("Bult#",f"sumpf/{n}",x,214,-2)
s.n("Stamm","Hindernis",position=V(4744,B+16),z_index=1,textur=s.t("sumpf/stamm"),formen=R((-88,-38,214,14)))

# ---------------------------------------------------------------- Die großen Tiere
s.n("Brocken1",szene="figuren/brocken.tscn",eltern="Figuren",position=V(1226,213),wo=V(1150,1300))
s.n("Brocken2",szene="figuren/brocken.tscn",eltern="Figuren",position=V(1480,213),wo=V(1410,1545),spiegeln=True)
s.n("Brocken3",szene="figuren/brocken.tscn",eltern="Figuren",position=V(2330,214),wo=V(2020,2600),spiegeln=True)
s.n("Brocken4",szene="figuren/brocken.tscn",eltern="Figuren",position=V(3830,213),wo=V(3760,3895))
s.n("Brocken5",szene="figuren/brocken.tscn",eltern="Figuren",position=V(4305,213),wo=V(4240,4375),spiegeln=True)
s.n("Brocken6",szene="figuren/brocken.tscn",eltern="Figuren",position=V(5310,240),wo=V(5130,5500),spur=1)
s.n("Brocken7",szene="figuren/brocken.tscn",eltern="Figuren",position=V(5722,240),wo=V(5520,5880),spiegeln=True,spur=-1)
s.n("Brocken8",szene="figuren/brocken.tscn",eltern="Figuren",position=V(6080,240),wo=V(5890,6270),spur=1)
s.n("Alter",szene="figuren/brocken.tscn",eltern="Figuren",position=V(4956,223),wo=V(4956,6368),traegt=True)
s.n("Ente1",szene="figuren/ente.tscn",eltern="Figuren",position=V(1268,206),wo=V(1236,1306))
s.n("Ente2",szene="figuren/ente.tscn",eltern="Figuren",position=V(1286,206),wo=V(1250,1312))
s.n("Ente3",szene="figuren/ente.tscn",eltern="Figuren",position=V(5560,206),wo=V(5500,5760))
s.n("Ente4",szene="figuren/ente.tscn",eltern="Figuren",position=V(6980,206),wo=V(6900,7060))
def reiher(x,y,sp=False,scheu=64):
    s.n("Reiher#",szene="figuren/vogel.tscn",eltern="Figuren",position=V(x,y),blattname="reiher",scheu=scheu,spiegeln=sp,ruft=True,flugtempo=64.0,kehrt_wieder=True)
reiher(284,212); reiher(1770,214,True); reiher(2334,185,True,96); reiher(3270,212,False,60); reiher(7020,213,True)

# ---------------------------------------------------------------- Der Anfang: ein Boot, umgedreht
s.bild("Boot","sumpf/boot",590,B+2,2)
s.n("Bett1","Schlafplatz",position=V(590,B),polster=5,breite=30,tuer_offen=52,tuer_zu=-2)
s.bild("Tuer","sumpf/matte",52,1,-3,eltern="Welt/Bett1")
s.bild("Lager1","sumpf/schilfbett",590,B+1,-1)
for i,x in enumerate((690,702,836,850,1882,1896,1908,2742)):
    s.n("Wurfstein#","Wurfding",position=V(x,B-3),z_index=5,textur=s.t("sumpf/wurfstein"),ton="stein",weite=150)

# ---------------------------------------------------------------- Stege
DECK=187
x=1950
plan="SSMSMMSMSMMS"
s.bild("Pfahl#","sumpf/pfahl2",1952,234,0)
for i,k in enumerate(plan):
    b=64 if k=="S" else 52
    m=x+b/2
    if k=="S":
        s.n("Steg#","Hindernis",position=V(m,DECK+11),z_index=2,textur=s.t(f"sumpf/steg{1+i%2}"),formen=R((-32,-11,64,9)))
    else:
        s.n("Morsch#","Bruch",position=V(m,DECK),z_index=2,textur=s.t(f"sumpf/morsch{1+i%2}"),breite=52.0,tiefe=22.0,haelt=1.5,ueberstand=1.0,ton="holz_splittern")
    x+=b
    s.bild("Pfahl#","sumpf/pfahl1" if i%2 else "sumpf/pfahl2",x-2,240,0)
print("Steg bis",x)
s.n("Stegstufe","Hindernis",position=V(x+16,B+1),z_index=2,textur=s.t("sumpf/steg1"),formen=R((-32,-8,64,8)))

# ---------------------------------------------------------------- Die Pfahlhütte
HB=150
s.bild("Innen","sumpf/huette_innen",3020,HB,-4)
s.bild("Dach","sumpf/huette_dach",3020,HB-62,14)
s.n("Boden1","Hindernis",position=V(2964,HB+11),z_index=2,textur=s.t("sumpf/steg1"),formen=R((-32,-11,64,8)))
for i,x in enumerate((3028,3092,3156,3220,3284)):
    s.n(f"Boden{i+2}","Hindernis",position=V(x,HB+11),z_index=2,textur=s.t(f"sumpf/steg{1+i%2}"),formen=R((-32,-11,64,8)))
for x in (2940,3010,3084,3150,3216,3280,3312):
    s.bild("Stelze#","sumpf/pfahl1",x,HB+82,0)
s.n("Aufstieg","Leiter",position=V(2924,B),z_index=1,hoehe=50.0,richtung=1.0,textur=s.t("haeuser/sprosse"))
s.n("Abstieg","Leiter",position=V(3330,212),z_index=1,hoehe=62.0,richtung=-1.0,textur=s.t("haeuser/sprosse"))
s.n("Bett2","Schlafplatz",position=V(3012,HB),polster=5,breite=32,tuer_offen=70,tuer_zu=0)
s.bild("Tuer","sumpf/matte",70,1,-3,eltern="Welt/Bett2")
s.bild("Lager2","sumpf/schilfbett",3012,HB+1,-1)
s.bild("Netze","sumpf/netze",3126,HB-6,-3)
s.n("RaumHuette","Klangraum",position=V(2946,90),bereich=Roh("Rect2(0, 0, 150, 62)"),raum=3)
s.n("Kochstelle",szene="gebiete/kochstelle.tscn",position=V(2830,B),z_index=1,holz=0.0)
s.bild("Sitz","sumpf/stein2",2797,B+2,-1)
s.n("Stock1","Stock",position=V(2976,HB-1),z_index=5,textur=s.t("innen/stock"),flamme=s.t("innen/flamme"))
s.bild("Gestell","sumpf/gestell",3226,HB,3)
s.n("Rohre","Rohrspiel",position=V(3226,HB),z_index=4,rohr=s.t("sumpf/rohr"),frosch=s.t("sumpf/quaker"),plaetze=P((-62,53),(-34,56),(4,53),(40,56),(66,53)))
for x,y in ((3164,204),(3192,207),(3230,204),(3266,207),(3292,204)): s.bild("Rosenblatt#","sumpf/seerose",x,y+2,3)

# ---------------------------------------------------------------- Unter den Bäumen
s.n("Wuermchen","Gluehwuermchen",z_index=20,plaetze=P((3500,150),(3700,146),(3950,144),(4180,146),(4430,144),(4720,140)))

# ---------------------------------------------------------------- Drüben: das Erste, was wie eine Straße aussieht
s.bild("Laterne1","sumpf/laterne",6900,214,-3)
s.bild("Laterne2","sumpf/laterne",7060,218,-3)
s.bild("First","sumpf/dachfirst",6980,222,-4)
s.bild("Laterne3","sumpf/laterne",7240,B+2,-3)

# ---------------------------------------------------------------- Die Floßfahrt, in echten Maßen
neu(True)
wasser("Kanal",3476,4566,tief=True,farbe="#1f5f58",klar=.5,ufer=.5)
s.n("Floss1","Floss",position=V(3535,B),z_index=4,textur=s.t("sumpf/floss"),wo=V(3535,4515))
for x in (3492,4560): s.bild("Pfahl#","sumpf/pfahl2",x,246,-1)
for x,n,fl in ((3400,3,0),(3640,2,1),(3790,1,0),(3985,3,1),(4120,2,0),(4290,1,1),(4470,3,0),(4600,2,1)): s.bild("Baum#",f"sumpf/baum{n}",x,B+(4 if x<3480 or x>4566 else 12),-7,spiegel=bool(fl))
for i,x in enumerate((3716,4204,4402)):
    # Darunter passt er nur geduckt hindurch.
    s.n("Quer#","Hindernis",position=V(x,242),z_index=12,textur=s.t(f"sumpf/querstamm{1+i%2}"),formen=R((-70,-80,140,16)))
s.n("Kanaltier1",szene="figuren/brocken.tscn",eltern="Figuren",position=V(3950,244),wo=V(3800,4110))
s.n("Kanaltier2",szene="figuren/brocken.tscn",eltern="Figuren",position=V(4330,244),wo=V(4200,4500),spiegeln=True)
s.n("Ente5",szene="figuren/ente.tscn",eltern="Figuren",position=V(3700,206),wo=V(3650,3790))
s.n("Ente6",szene="figuren/ente.tscn",eltern="Figuren",position=V(3724,206),wo=V(3670,3800))
for x,y in ((3580,204),(3606,206),(3648,204),(3830,205),(3860,207),(4060,204),(4140,206),(4260,204),(4436,206),(4462,204)): s.bild("Rosenblatt#","sumpf/seerose",x,y+2,14)

# ---------------------------------------------------------------- Ein Schlafplatz unter Brettern, die für die Stege da lagen
s.bild("Unterstand","sumpf/unterstand",6122,B+2,2)
s.n("Bett3","Schlafplatz",position=V(6122,B),polster=5,breite=30,tuer_offen=44,tuer_zu=2)
s.bild("Tuer","sumpf/matte",44,1,-3,eltern="Welt/Bett3")
s.bild("Lager3","sumpf/schilfbett",6122,B+1,-1)

# ---------------------------------------------------------------- Die Stege mit den Lücken, in echten Maßen
szene.SCHIEBEN[:] = [(6040, PLATZ)]
wasser("Unterstegen",6072,6950,tief=True,farbe="#1c5a5c",klar=.5,ufer=.5)
def steg(x,art="S"):
    if art=="S": s.n("Steg#","Hindernis",position=V(x+32,DECK+11),z_index=2,textur=s.t(f"sumpf/steg{1+x%2}"),formen=R((-32,-11,64,9)))
    else: s.n("Morsch#","Bruch",position=V(x+26,DECK),z_index=2,textur=s.t("sumpf/morsch1"),breite=52.0,tiefe=22.0,haelt=1.9,ueberstand=1.0,ton="holz_splittern")
    for px in ((x+4,x+60) if art=="S" else (x+50,)): s.bild("Pfahl#","sumpf/pfahl2",px,DECK+54,0)
s.n("Stegstufe2","Hindernis",position=V(6068,B+1),z_index=2,textur=s.t("sumpf/steg1"),formen=R((-32,-8,64,8)))
for x in (6084,6148,6328,6392,6572,6688,6868): steg(x)
steg(6636,"M")
for i,x in enumerate((6270,6514,6810)): s.n(f"Luecke{i+1}","Luecke",position=V(x,DECK),breite=116.0)
s.n("Planke1","Planke",position=V(6270,DECK),z_index=3,textur=s.t("sumpf/planke"))
s.n("Stegstufe3","Hindernis",position=V(6946,B+1),z_index=2,textur=s.t("sumpf/steg1"),formen=R((-32,-8,64,8)))
s.n("Stegtier",szene="figuren/brocken.tscn",eltern="Figuren",position=V(6600,240),wo=V(6300,6880))
reiher(6420,185,True,70)
for x,n,fl in ((6240,2,0),(6500,1,1),(6760,3,0)): s.bild("Baum#",f"sumpf/baum{n}",x,B+14,-8,spiegel=bool(fl))
neu(False)

# ---------------------------------------------------------------- Der letzte Schlafplatz: noch ein Boot, das keiner mehr braucht
s.bild("Boot2","sumpf/boot",6640,B+2,2,spiegel=True)
s.n("Bett4","Schlafplatz",position=V(6640,B),polster=5,breite=30,tuer_offen=52,tuer_zu=-2)
s.bild("Tuer","sumpf/matte",52,1,-3,eltern="Welt/Bett4")
s.bild("Lager4","sumpf/schilfbett",6640,B+1,-1)

# ---------------------------------------------------------------- Schilf
def schilf(von,bis,z=-2): s.n("Schilf#","Gras",z_index=z,textur=s.t("land/schilf"),von=szene.S(von),bis=szene.S(bis),tiefer=2.0,weicht=z>0)
for v,b in ((190,232),(326,372),(868,920),(1046,1066),(1118,1140),(1376,1392),(1838,1890),(1936,1976),(2636,2690),(3108,3146),(3336,3380),(3506,3546),(3672,3684),(4640,4690),(4876,4920),(6396,6450),(6812,6846),(7104,7150)): schilf(v,b)
for v,b in ((206,226),(334,352),(886,908),(1856,1876),(2648,2668),(4664,4680),(6410,6426),(6822,6840)): schilf(v,b,14)

# ---------------------------------------------------------------- Kleinigkeiten
def klein(name,tex,bilder,x,y,z=4,**k):
    b,h=s.groesse(tex); b//=bilder
    s.n(name,"Kleinigkeit",position=V(x,y),z_index=z,texture=s.t(tex),centered=False,offset=V(-(b//2),-h),hframes=bilder,**k)
klein("Schnecke","sumpf/schnecke",10,420,B+1,weite=16.0,tempo=7.0,bleibt=True)
klein("Rose1","sumpf/rose",8,276,204,14,weite=16.0,anlass=1,geduld=1.1,tempo=6.0,bleibt=True,stelle=V(0,-4))
klein("Pilze1","sumpf/pilze",10,772,B+1,3,weite=14.0,tempo=9.0,ton="sprung",ton_db=-34.0)
klein("Laeufer1","sumpf/laeufer",10,962,204,14,weite=30.0,tempo=11.0,weg=V(26,0),mit_ihm=True)
klein("Netz1","sumpf/netz",7,1934,B-18,12,weite=9.0,stelle=V(0,18),tempo=12.0,ton="tropft",ton_db=-26.0)
klein("Molch","sumpf/molch",9,2756,B+1,4,weite=22.0,tempo=12.0,weg=V(22,0),ton="platsch",ton_db=-30.0,ton_hoehe=1.7)
klein("Rose2","sumpf/rose",8,3178,204,14,weite=14.0,anlass=0,tempo=6.0,bleibt=True,stelle=V(0,-54))
klein("Libelle","land/libelle",16,836,186,14,weite=34.0,weg=V(70,-46),tempo=12.0,stelle=V(0,14))
klein("Pilze2","sumpf/pilze",10,4820,B+1,3,weite=14.0,tempo=9.0,ton="sprung",ton_db=-34.0)
klein("Schnecke2","sumpf/schnecke",10,6580,B+1,weite=16.0,tempo=7.0,bleibt=True)
klein("Netz2","sumpf/netz",7,6750,B-20,12,weite=9.0,stelle=V(0,20),tempo=12.0,ton="tropft",ton_db=-26.0)
s.n("Hauptperson",None,"Figuren",extra=' index="0"',position=V(16,B))
s.n("Tageslauf","Tageslauf",".",erster_platz=Roh('NodePath("../Welt/Bett1")'),szenenname="sumpf")
s.n("AufDemSee","AufDemSee",".")
s.n("Ablauf","Sumpf",".",dunkel=V4(3440,3570,4620,4800))
s.schreibe("gebiete/sumpf.tscn")
