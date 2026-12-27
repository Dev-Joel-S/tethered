class_name Antworten
extends Node2D
## Die Antworten unter dem Helden. Schweigen steht immer als letzter Eintrag da.

const ZEILE := 14.0
const SCHRIFTGROESSE := 10
const HELL := Color(0.95, 0.96, 0.93)
const MATT := Color(0.56, 0.62, 0.65)
const GRUND := Color(0.03, 0.04, 0.055, 0.72)

var figur: Node2D
var texte := PackedStringArray()
var wahl := 0

var _breite := 0.0
var _ziel_alpha := 0.0
var _schrift: Font


func _ready() -> void:
	_schrift = ThemeDB.get_project_theme().default_font
	modulate.a = 0.0


func zeige(eintraege: PackedStringArray) -> void:
	texte = eintraege
	wahl = 0
	_breite = 0.0
	for t in texte:
		_breite = maxf(_breite, _schrift.get_string_size(t, HORIZONTAL_ALIGNMENT_LEFT, -1, SCHRIFTGROESSE).x)
	_breite = ceilf(_breite) + 24.0
	_ziel_alpha = 1.0
	queue_redraw()


func verschwinde() -> void:
	_ziel_alpha = 0.0


func waehle(schritt: int) -> void:
	wahl = posmod(wahl + schritt, texte.size())
	queue_redraw()


func _physics_process(delta: float) -> void:
	modulate.a = move_toward(modulate.a, _ziel_alpha, delta * 5.0)
	if modulate.a <= 0.0 or not is_instance_valid(figur):
		return
	var punkt := get_viewport().get_canvas_transform() * figur.global_position
	var hoch := texte.size() * ZEILE + 6.0
	position = Vector2(
		clampf(punkt.x - _breite / 2.0, 6.0, 474.0 - _breite),
		minf(punkt.y + 9.0, 266.0 - hoch)).round()


func _draw() -> void:
	draw_rect(Rect2(0, 0, _breite, texte.size() * ZEILE + 6.0), GRUND)
	for i in texte.size():
		var y := 3.0 + i * ZEILE
		var gewaehlt := i == wahl
		if gewaehlt:
			draw_rect(Rect2(3, y + 1.0, 2, ZEILE - 3.0), HELL)
		draw_string(_schrift, Vector2(12 if gewaehlt else 10, y + 10.0), texte[i], HORIZONTAL_ALIGNMENT_LEFT, -1, SCHRIFTGROESSE, HELL if gewaehlt else MATT)
