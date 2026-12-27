class_name Schwebeteilchen
extends Node2D
## Staub, Asche oder Laub, das durchs Bild treibt. Sehr billig: nur ein paar Punkte.

@export var anzahl := 26
@export var drift := Vector2(-9.0, 7.0)
@export var schwanken := 6.0
@export var farbe := Color(0.85, 0.88, 0.9, 0.4)
@export var groesse := 1.0

var _p := PackedVector2Array()
var _phase := PackedFloat32Array()
var _zeit := 0.0


func _ready() -> void:
	process_physics_priority = 110
	for i in anzahl:
		_p.append(Vector2(randf() * 500.0, randf() * 290.0))
		_phase.append(randf() * TAU)


func _physics_process(delta: float) -> void:
	_zeit += delta
	for i in anzahl:
		_p[i] += (drift * (0.5 + fmod(_phase[i], 1.0)) + Vector2(sin(_zeit * 0.9 + _phase[i]) * schwanken, 0.0)) * delta
	queue_redraw()


func _draw() -> void:
	var kamera := get_viewport().get_camera_2d()
	if kamera == null:
		return
	var ecke := kamera.global_position - Vector2(250, 145)
	for i in anzahl:
		var tiefe := 0.6 + 0.8 * fmod(_phase[i] * 1.7, 1.0)
		var q := _p[i] - ecke * tiefe
		var ort := ecke + Vector2(fposmod(q.x, 500.0), fposmod(q.y, 290.0))
		var g := groesse if tiefe < 1.1 else groesse + 1.0
		draw_rect(Rect2(ort.round() - global_position, Vector2(g, 1.0 if groesse < 2.0 else 2.0)), Color(farbe, farbe.a * (0.5 + 0.5 * sin(_zeit * 0.7 + _phase[i]))))
