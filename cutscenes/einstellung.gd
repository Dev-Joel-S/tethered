class_name Einstellung
extends Resource
## Ein Bild einer Cutscene: Bild, Dauer, Fahrt, Ton und auf Wunsch der Faden darüber.

@export var bild: Texture2D
@export var dauer := 2.0

@export_group("Fahrt")
## Lage der linken oberen Bildecke auf dem Schirm, am Anfang und am Ende.
@export var von := Vector2.ZERO
@export var bis := Vector2.ZERO
## 0 gleichmäßig, 1 läuft weich aus, -1 beschleunigt.
@export_range(-1.0, 1.0) var auslaufen := 0.0
@export var wackeln := 0.0

@export_group("Figur")
## Zweite Ebene über dem Bild. Leer lassen, wenn alles in einem Bild gezeichnet ist.
@export var figur: Texture2D
@export var figur_von := Vector2.ZERO
@export var figur_bis := Vector2.ZERO
@export var figur_drehung_von := 0.0
@export var figur_drehung_bis := 0.0
@export var figur_groesse_von := 1.0
@export var figur_groesse_bis := 1.0

@export_group("Faden")
## Ausschalten, wenn der Faden schon im Bild gezeichnet ist.
@export var faden_zeigen := false
## Wo er sitzt, gemessen in der Figur (ohne Figur: im Bild).
@export var faden_kopf := Vector2.ZERO
@export var faden_sichtbar_von := 1.0
@export var faden_sichtbar_bis := 1.0
@export var faden_spannung_von := 0.2
@export var faden_spannung_bis := 0.2
@export var faden_dicke := 2.0
## Zeigt den Faden formatfüllend aus der Nähe.
@export var faden_nah := false
## Sekunde, in der er reißt. Kleiner als 0: gar nicht.
@export var riss_bei := -1.0

@export_group("Ton und Blende")
@export var ton := ""
@export var ton_db := 0.0
@export var ton_ab := 0.0
@export var umgebung := ""
## Blendet zu Beginn aus dieser Farbe ein.
@export var blende_dauer := 0.0
@export var blende_farbe := Color.BLACK
