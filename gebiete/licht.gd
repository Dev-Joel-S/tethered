@tool
class_name Licht
extends Sprite2D
## Weicher Lichtschein, wird zum Bild addiert.

@export var farbe := Color(0.88, 0.78, 0.4, 0.3):
	set(wert):
		farbe = wert
		self_modulate = farbe
## 0 ruhig, 1 flackert stark.
@export_range(0.0, 1.0) var flackern := 0.0
## Fällt ab und zu ganz aus, wie eine sterbende Laterne.
@export var aussetzer := false
## Blinkt im Takt dieser Sekunden, 0 schaltet das ab.
@export var blinken := 0.0
@export var blinkton := ""

var _zeit := 0.0
var _aus := 0.0
var _an := false


func _ready() -> void:
	self_modulate = farbe
	_zeit = randf() * 50.0
	set_process(not Engine.is_editor_hint() and (flackern > 0.0 or aussetzer or blinken > 0.0))


func _process(delta: float) -> void:
	_zeit += delta
	var s := 1.0 + flackern * (0.24 * sin(_zeit * 9.0) + 0.17 * sin(_zeit * 23.7 + 1.0))
	if aussetzer:
		_aus -= delta
		if _aus < -3.0 and randf() < delta * 0.6:
			_aus = randf_range(0.1, 0.9)
		if _aus > 0.0:
			s *= 0.12 if fmod(_zeit * 11.0, 1.0) < 0.7 else 0.8
	if blinken > 0.0:
		var an := fmod(_zeit, blinken) < blinken * 0.5
		if an != _an and not blinkton.is_empty():
			Klang.spiele_bei(self, blinkton, -20.0 if an else -23.0, 240.0)
		_an = an
		s *= 1.0 if an else 0.0
	self_modulate = Color(farbe, farbe.a * s)
