class_name Sprechblase
extends Node2D
## Eine Sprechblase, die ihrer Figur folgt. Sitzt seitlich vom Kopf, damit der Faden frei bleibt.

signal fertig

const BREIT := 156.0
const ZEILE := 12.0
const RAND := Vector2(7.0, 5.0)
const ZEICHEN_PRO_SEKUNDE := 34.0
const SCHRIFTGROESSE := 10

@export var grund := Color(0.055, 0.07, 0.09, 0.93)
@export var kante := Color(0.36, 0.43, 0.48, 0.9)
@export var schriftfarbe := Color(0.9, 0.93, 0.93)

var figur: Node2D
## -1: Blase links vom Kopf, 1: rechts.
var seite := 1.0
var stimme := ""
var stimmhoehe := 1.0

var _text := ""
var _zeilen := PackedStringArray()
var _gesamt := 0
var _gezeigt := 0.0
var _warten := 0.0
var _laeuft := false
var _zoegert := false
var _zeit := 0.0
var _groesse := Vector2.ZERO
var _ziel_alpha := 0.0
var _schrift: Font
var _spitze := Vector2.ZERO


func _ready() -> void:
	_schrift = ThemeDB.get_project_theme().default_font
	modulate.a = 0.0


## Schreibt einen Satz Zeichen für Zeichen.
func sprich(text: String) -> void:
	_text = text
	_umbrechen()
	_gezeigt = 0.0
	_warten = 0.0
	_laeuft = true
	_zoegert = false
	_ziel_alpha = 1.0
	queue_redraw()


## Drei Punkte, die nach und nach erscheinen.
func zoegere() -> void:
	_zoegert = true
	_laeuft = false
	_zeit = 0.0
	_zeilen = PackedStringArray(["…"])
	_groesse = Vector2(20.0, ZEILE) + RAND * 2.0
	_ziel_alpha = 1.0
	queue_redraw()


func sofort() -> void:
	if _laeuft:
		_gezeigt = _gesamt
		_laeuft = false
		queue_redraw()
		fertig.emit()


func verschwinde() -> void:
	_ziel_alpha = 0.0
	_laeuft = false
	_zoegert = false


func schreibt() -> bool:
	return _laeuft


func _breite(text: String) -> float:
	return _schrift.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, SCHRIFTGROESSE).x


func _umbrechen() -> void:
	# Möglichst gleich lange Zeilen: erst zählen, dann die Breite so weit verringern wie es geht.
	var grenze := BREIT
	_zeilen = _teile(grenze)
	var anzahl := _zeilen.size()
	while anzahl > 1 and grenze > 50.0:
		grenze -= 6.0
		var versuch := _teile(grenze)
		if versuch.size() > anzahl:
			break
		_zeilen = versuch
	var weit := 0.0
	_gesamt = 0
	for z in _zeilen:
		weit = maxf(weit, _breite(z))
		_gesamt += z.length()
	_groesse = Vector2(ceilf(weit), _zeilen.size() * ZEILE) + RAND * 2.0


func _teile(grenze: float) -> PackedStringArray:
	var aus := PackedStringArray()
	var zeile := ""
	for wort in _text.split(" "):
		var probe := wort if zeile.is_empty() else zeile + " " + wort
		if _breite(probe) > grenze and not zeile.is_empty():
			aus.append(zeile)
			zeile = wort
		else:
			zeile = probe
	aus.append(zeile)
	return aus


func _physics_process(delta: float) -> void:
	modulate.a = move_toward(modulate.a, _ziel_alpha, delta * 6.0)
	if modulate.a <= 0.0:
		return
	_folgen()
	if _zoegert:
		_zeit += delta
		queue_redraw()
	elif _laeuft:
		_schreiben(delta)


func _schreiben(delta: float) -> void:
	if _warten > 0.0:
		_warten -= delta
		return
	var vorher := int(_gezeigt)
	_gezeigt = minf(_gezeigt + ZEICHEN_PRO_SEKUNDE * delta, _gesamt)
	var jetzt := int(_gezeigt)
	if jetzt > vorher:
		queue_redraw()
		var z := _zeichen(jetzt - 1)
		if z in ".!?" and jetzt < _gesamt:
			_warten = 0.3
		elif z == "…":
			_warten = 0.45
		elif z == ",":
			_warten = 0.13
		elif jetzt % 3 == 1 and not stimme.is_empty() and z != " ":
			Klang.spiele(stimme, -17.0, stimmhoehe, 0.09)
	if jetzt >= _gesamt:
		_laeuft = false
		fertig.emit()


func _zeichen(nummer: int) -> String:
	for z in _zeilen:
		if nummer < z.length():
			return z[nummer]
		nummer -= z.length()
	return ""


## Bleibt am Kopf der Figur, auch wenn sich die Kamera bewegt, und immer im Bild.
func _folgen() -> void:
	if not is_instance_valid(figur):
		return
	var punkt: Vector2 = get_viewport().get_canvas_transform() * (figur.call("sprechpunkt") as Vector2)
	var x := punkt.x + 5.0 if seite > 0.0 else punkt.x - 5.0 - _groesse.x
	var ecke := Vector2(clampf(x, 5.0, 475.0 - _groesse.x), maxf(5.0, punkt.y - _groesse.y - 9.0))
	position = ecke.round()
	var spitze := (punkt - position).round()
	if spitze != _spitze:
		_spitze = spitze
		queue_redraw()


func _draw() -> void:
	var b := _groesse.x
	var h := _groesse.y
	# Kante und Fläche mit abgeschrägten Ecken
	_kasten(Rect2(-1, -1, b + 2, h + 2), kante)
	_kasten(Rect2(0, 0, b, h), grund)
	var fuss := clampf(_spitze.x, 7.0, b - 8.0)
	var zur_seite := signf(_spitze.x - fuss)
	for i in 5:
		var links: float = fuss - 3.0 + (float(i) if zur_seite > 0.0 else 0.0) + (0.0 if zur_seite != 0.0 else i * 0.5)
		var weit: float = 6.0 - i
		draw_rect(Rect2(roundf(links) - 1.0, h + i, weit + 2.0, 1.0), kante)
		draw_rect(Rect2(roundf(links), h + i - (1.0 if i == 0 else 0.0), weit, 2.0 if i == 0 else 1.0), grund)
	if _zoegert:
		for i in 3:
			if _zeit > 0.22 * i:
				draw_rect(Rect2(RAND.x + 4.0 + i * 5.0, h / 2.0, 2.0, 2.0), schriftfarbe)
		return
	var rest := int(_gezeigt)
	var y := RAND.y + 9.0
	for z in _zeilen:
		if rest <= 0:
			break
		draw_string(_schrift, Vector2(RAND.x, y), z.left(rest), HORIZONTAL_ALIGNMENT_LEFT, -1, SCHRIFTGROESSE, schriftfarbe)
		rest -= z.length()
		y += ZEILE


func _kasten(r: Rect2, f: Color) -> void:
	draw_rect(Rect2(r.position + Vector2(2, 0), r.size - Vector2(4, 0)), f)
	draw_rect(Rect2(r.position + Vector2(0, 2), Vector2(1, r.size.y - 4)), f)
	draw_rect(Rect2(r.position + Vector2(1, 1), Vector2(1, r.size.y - 2)), f)
	draw_rect(Rect2(r.position + Vector2(r.size.x - 2, 1), Vector2(1, r.size.y - 2)), f)
	draw_rect(Rect2(r.position + Vector2(r.size.x - 1, 2), Vector2(1, r.size.y - 4)), f)
