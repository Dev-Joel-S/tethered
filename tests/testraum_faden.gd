extends Node2D
## Testraum für den Faden. Direkt mit F6 starten.

const HILFE := "U/J Länge   I/K Spannung   O/L Sichtbarkeit   N/M Rissstelle   X reißen   C neu   B 10 Fäden mehr"

var _fadenszene: PackedScene = preload("res://faden/faden.tscn")
var _mehr: Array[Faden] = []

@onready var hauptperson: Hauptperson = $Hauptperson
@onready var kamera: Kamera = $Kamera
@onready var anzeige: Label = $Anzeige/Text


func _ready() -> void:
	kamera.ziel = hauptperson
	kamera.springen()
	hauptperson.faden.sichtbarkeit = 1.0
	hauptperson.faden.spannung = 0.15
	hauptperson.faden.boden_y = 199.0


func _process(_delta: float) -> void:
	var f := hauptperson.faden
	anzeige.text = "%s\nLänge %.0f   Spannung %.2f   Sichtbarkeit %.2f   Riss %.2f   Fäden %d   Bilder/s %d" % [
		HILFE, f.laenge, f.spannung, f.sichtbarkeit, f.riss, _mehr.size() + 1, Engine.get_frames_per_second()]


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.is_pressed():
		return
	var f := hauptperson.faden
	match (event as InputEventKey).physical_keycode:
		KEY_U: f.laenge += 10.0
		KEY_J: f.laenge -= 10.0
		KEY_I: f.spannung = minf(1.0, f.spannung + 0.05)
		KEY_K: f.spannung = maxf(0.0, f.spannung - 0.05)
		KEY_O: f.sichtbarkeit = minf(1.0, f.sichtbarkeit + 0.05)
		KEY_L: f.sichtbarkeit = maxf(0.0, f.sichtbarkeit - 0.05)
		KEY_M: f.riss = minf(1.0, f.riss + 0.05)
		KEY_N: f.riss = maxf(0.0, f.riss - 0.05)
		KEY_X: f.reissen()
		KEY_C: f.gerissen = false
		KEY_B: mehr_faeden(10)


func mehr_faeden(anzahl: int) -> void:
	for i in anzahl:
		var neu: Faden = _fadenszene.instantiate()
		neu.position = Vector2(randf_range(20.0, 940.0), 170.0)
		neu.spannung = randf()
		add_child(neu)
		_mehr.append(neu)
