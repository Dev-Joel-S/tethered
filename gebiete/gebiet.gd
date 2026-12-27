class_name Gebiet
extends Node2D
## Grundlage aller Gebiete: Farben, Kamera, Nebel, Übergang zum nächsten Gebiet.

## Bitte an die Hauptszene, zur nächsten Szene zu wechseln.
signal weiter(szenenname: String, farbe: Color, raus: float, rein: float)

@export var palette: Palette
@export var breite := 2000.0
@export var umgebungston := ""
@export var umgebung_db := 0.0
@export var schritt_ton := "schritt_erde"
## Dorthin geht es am rechten Rand weiter. Leer lassen, wenn das Gebiet anders endet.
@export var danach := ""
## Läuft der Held von links ins Bild?
@export var hereinlaufen := false

var verlassen := false

@onready var held: Held = $Figuren/Held
@onready var kamera: Kamera = $Kamera
@onready var _nach: ShaderMaterial = ($Nachbearbeitung/Flaeche as ColorRect).material


func _ready() -> void:
	kamera.grenze_rechts = breite
	kamera.ziel = held
	held.schritt_ton = schritt_ton
	_einfaerben()
	_farbkraft()
	kamera.springen()
	if not umgebungston.is_empty():
		Klang.umgebung(umgebungston, 2.5, umgebung_db)
	if hereinlaufen:
		_hereinlaufen()
	_bereit()


## Für Gebiete zum Überschreiben.
func _bereit() -> void:
	pass


func _exit_tree() -> void:
	Dialog.abbrechen()


func _einfaerben() -> void:
	var himmel := ($Himmel/Flaeche as ColorRect).material as ShaderMaterial
	himmel.set_shader_parameter("oben", palette.himmel_oben)
	himmel.set_shader_parameter("unten", palette.himmel_unten)
	himmel.set_shader_parameter("licht", palette.licht)
	_nach.set_shader_parameter("vignette", palette.vignette)
	for k in _alle(self):
		if k.has_method("einfaerben"):
			k.call("einfaerben", palette)


func _alle(knoten: Node) -> Array[Node]:
	var aus: Array[Node] = []
	for k in knoten.get_children():
		aus.append(k)
		aus.append_array(_alle(k))
	return aus


## 0 am linken Rand, 1 am rechten.
func fortschritt() -> float:
	return clampf(held.global_position.x / breite, 0.0, 1.0)


func _farbkraft() -> void:
	_nach.set_shader_parameter("farbkraft", lerpf(palette.farbkraft_anfang, palette.farbkraft_ende, fortschritt()))


func _physics_process(_delta: float) -> void:
	_farbkraft()
	if held.global_position.x < 10.0 and held.zustand != Held.Zustand.GEFUEHRT:
		held.global_position.x = 10.0
	elif danach.is_empty() and held.global_position.x > breite - 10.0:
		held.global_position.x = breite - 10.0
	if not danach.is_empty() and not verlassen and held.global_position.x > breite - 14.0:
		verlassen = true
		held.steuerbar = false
		held.automatik = 1.0
		weiter.emit(danach, palette.nebel.darkened(0.35), 1.1, 1.4)


func _hereinlaufen() -> void:
	held.steuerbar = false
	held.automatik = 1.0
	await warte(1.1)
	if not verlassen:
		held.automatik = 0.0
		held.steuerbar = true


## Wartet Spielzeit. Endet still, wenn das Gebiet vorher verschwindet.
func warte(sekunden: float) -> Signal:
	return create_tween().tween_interval(sekunden).finished
