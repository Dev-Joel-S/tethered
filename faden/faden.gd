class_name Faden
extends Node2D
## Der Faden. Eine Verlet-Kette vom Kopf (Position dieses Knotens) nach oben aus dem Bild.
##
## An einen Kopf hängen: Szene als Kind des Kopf-Markers einsetzen, fertig.
## Loses Stück: oben_frei einschalten, zum Fallenlassen loslassen() aufrufen.

## Der Faden ist gerade gerissen. Der Punkt liegt an der Rissstelle (Weltkoordinaten).
signal riss_passiert(punkt: Vector2)

## Länge in Pixeln.
@export_range(8.0, 600.0) var laenge := 230.0:
	set(wert):
		laenge = maxf(8.0, wert)
		if is_inside_tree() and not gerissen:
			_auslegen()
## 0 hängt locker, 1 ist straff.
@export_range(0.0, 1.0) var spannung := 0.15
## 0 unsichtbar, 1 voll sichtbar.
@export_range(0.0, 1.0) var sichtbarkeit := 1.0
## Stelle, an der er reißt: 0 am Kopf, 1 ganz oben.
@export_range(0.0, 1.0) var riss := 0.2
## Einschalten lässt ihn reißen, Ausschalten setzt ihn neu.
@export var gerissen := false:
	get:
		return _gerissen
	set(wert):
		if wert == _gerissen:
			return
		if wert:
			reissen()
		else:
			_gerissen = false
			_auslegen()

@export_group("Feinheiten")
@export_range(4, 60) var abschnitte := 22
@export var farbe := Color(0.8, 0.06, 0.1)
@export var dicke := 1.0
## So fein, wie der Bildschirm es hergibt, schmaler als ein Spielpixel (siehe Bild).
@export var hauchduenn := false
## Weicher Schein um den Faden. 0 lässt nur die feine Linie übrig.
@export_range(0.0, 1.0) var schein := 0.0
@export var wind := 1.0
## Wie sehr der ganze Faden waagerecht mit dem Kopf wandert: 0 schleppt nach, 1 bleibt senkrecht.
@export_range(0.0, 1.0) var mitgehen := 0.0
## Ab diesem Anteil der Länge verblasst er nach oben.
@export_range(0.0, 1.0) var verblassen_ab := 0.45
## Kein Anker oben: ein loses Stück.
@export var oben_frei := false
## Loses Stück bleibt auf dieser Höhe liegen (Weltkoordinaten).
@export var boden_y := INF

## Fester Anker oben, zum Beispiel für den Sturz. Sonst schwebt der Anker über dem Kopf.
var anker := Vector2.ZERO
var anker_fest := false

const DURCHGAENGE := 7
const RAND := 60.0

var _p := PackedVector2Array()
var _alt := PackedVector2Array()
var _gerissen := false
var _schnitt := -1
var _oben_rest := 0.0
var _unten_los := false
var _letzter_kopf := Vector2.ZERO
var _zeit := 0.0
var _schlaeft := false
var _ruhe := 0.0


func _ready() -> void:
	_zeit = randf() * 100.0
	_auslegen()


## Legt die Kette gerade aus.
func _auslegen() -> void:
	var kopf := global_position
	_letzter_kopf = kopf
	_schnitt = -1
	_unten_los = false
	_ruhe = 0.0
	if not anker_fest:
		anker = kopf + Vector2(0.0, -laenge)
	var ende := kopf + Vector2(0.0, laenge) if oben_frei else anker
	_p.resize(abschnitte + 1)
	for i in abschnitte + 1:
		_p[i] = kopf.lerp(ende, float(i) / abschnitte)
	_alt = _p.duplicate()


## Setzt einen festen oberen Anker (Weltkoordinaten).
func verankern(punkt: Vector2) -> void:
	anker_fest = true
	anker = punkt
	_auslegen()


## Kraft, mit der ein gedehnter Faden am Kopf zieht. Null, solange er nicht länger ist als laenge.
func zugkraft(steifheit := 6.0) -> Vector2:
	if gerissen or oben_frei:
		return Vector2.ZERO
	var weg := anker - global_position
	var zuviel := weg.length() - laenge
	return weg.normalized() * zuviel * steifheit if zuviel > 0.0 else Vector2.ZERO


## Wie weit er gerade über seine Länge gedehnt ist (0 = gar nicht).
func dehnung() -> float:
	return maxf(0.0, (anker - global_position).length() / laenge - 1.0)


func reissen() -> void:
	if _gerissen or _p.is_empty():
		return
	_gerissen = true
	_schnitt = clampi(roundi(riss * abschnitte), 1, abschnitte - 1)
	_oben_rest = 1.0
	# Beide Enden schnellen auseinander.
	for i in abschnitte + 1:
		if i > _schnitt:
			_alt[i] = _p[i] + Vector2(randf_range(-1.5, 1.5), randf_range(5.0, 8.0))
		else:
			_alt[i] = _p[i] + Vector2(randf_range(-2.0, 2.0), randf_range(-3.0, -1.0))
	riss_passiert.emit(_p[_schnitt])


## Lässt das untere Ende los, der Faden fällt.
func loslassen() -> void:
	_unten_los = true
	_ruhe = 0.0


func _im_bild() -> bool:
	var kamera := get_viewport().get_camera_2d()
	if kamera == null:
		return true
	var halb := get_viewport_rect().size / 2.0
	var mitte := kamera.get_screen_center_position()
	return absf(global_position.x - mitte.x) < halb.x + RAND and global_position.y > mitte.y - halb.y - 20.0


func _physics_process(delta: float) -> void:
	# Unsichtbar oder außerhalb des Bildes wird nicht gerechnet.
	if sichtbarkeit <= 0.004 or (not oben_frei and not _im_bild()):
		if not _schlaeft:
			_schlaeft = true
			queue_redraw()
		return
	if _schlaeft:
		_schlaeft = false
		if not gerissen:
			_auslegen()
	_zeit += delta
	var kopf := global_position
	var sprung := kopf - _letzter_kopf
	if sprung.length() > 60.0 and not _unten_los:
		for i in _p.size():
			_p[i] += sprung
			_alt[i] += sprung
		if not anker_fest:
			anker += sprung
	elif mitgehen > 0.0 and not gerissen and not oben_frei:
		var mit := Vector2(sprung.x * mitgehen, 0.0)
		for i in _p.size():
			_p[i] += mit
			_alt[i] += mit
		if not anker_fest:
			anker += mit
	_letzter_kopf = kopf
	if not anker_fest and not gerissen:
		anker.x = lerpf(anker.x, kopf.x, 1.0 - exp(-lerpf(1.1, 7.0, spannung) * delta))
		anker.y = kopf.y - laenge
	if _ruhe > 1.5:
		return
	_schritt(delta)
	queue_redraw()


func _schritt(delta: float) -> void:
	var n := abschnitte
	var kopf := global_position
	var lose := oben_frei or gerissen
	var daempfung := lerpf(0.985, 0.95, spannung)
	var dt2 := delta * delta
	if gerissen and _oben_rest > 0.0:
		_oben_rest = maxf(0.0, _oben_rest - delta * 0.55)
		anker.y -= (260.0 + (1.0 - _oben_rest) * 900.0) * delta
	var letzte := 0.0
	for i in n + 1:
		var jetzt := _p[i]
		var v := (jetzt - _alt[i]) * daempfung
		_alt[i] = jetzt
		var unten := lose and (i <= _schnitt or _schnitt < 0)
		var kraft := Vector2(0.0, 330.0 if unten else -46.0)
		var welle := sin(_zeit * 1.3 + i * 0.42) + 0.6 * sin(_zeit * 2.1 - i * 0.27)
		kraft.x += welle * wind * (10.0 if unten else lerpf(26.0, 5.0, spannung))
		if spannung > 0.75 and not unten:
			kraft.x += sin(_zeit * 74.0 + i * 1.7) * (spannung - 0.75) * 900.0
		jetzt += v + kraft * dt2
		if jetzt.y > boden_y:
			jetzt.y = boden_y
			_alt[i] = Vector2(lerpf(_alt[i].x, jetzt.x, 0.6), boden_y)
		letzte = maxf(letzte, absf(v.x) + absf(v.y))
		_p[i] = jetzt
	if _unten_los:
		_ruhe = _ruhe + delta if letzte < 0.12 else 0.0

	# Ruhelänge: straff ist kürzer als der Abstand zum Anker, locker etwas länger.
	var ganz := laenge
	if not lose:
		ganz = maxf(laenge, (anker - kopf).length()) * lerpf(1.05, 0.985, spannung)
	var stueck := ganz / n
	for durchgang in DURCHGAENGE:
		if not _unten_los:
			_p[0] = kopf
		if not oben_frei and (not gerissen or _oben_rest > 0.0):
			_p[n] = anker
		for i in n:
			if i == _schnitt:
				continue
			var a := _p[i]
			var b := _p[i + 1]
			var weg := b - a
			var d := weg.length()
			if d < 0.0001 or (lose and i < _schnitt and d < stueck):
				continue
			var k := weg * ((d - stueck) / d * 0.5)
			var a_fest := i == 0 and not _unten_los
			var b_fest := i + 1 == n and not oben_frei and not gerissen
			if a_fest:
				_p[i + 1] = b - k * 2.0
			elif b_fest:
				_p[i] = a + k * 2.0
			else:
				_p[i] = a + k
				_p[i + 1] = b - k
	if not _unten_los:
		_p[0] = kopf


func _draw() -> void:
	if _schlaeft or _p.size() < 2 or sichtbarkeit <= 0.004:
		return
	if _schnitt < 0:
		_zeichne(0, abschnitte, 1.0)
	else:
		_zeichne(0, _schnitt, 1.0)
		if _oben_rest > 0.0:
			_zeichne(_schnitt + 1, abschnitte, minf(1.0, _oben_rest * 1.6))


func _zeichne(von: int, bis: int, staerke: float) -> void:
	if bis <= von:
		return
	var linie := PackedVector2Array()
	var farben := PackedColorArray()
	var rand := PackedColorArray()
	var hier := global_position
	for i in range(von, bis + 1):
		linie.append(_p[i] - hier)
		var a := sichtbarkeit * staerke
		if not oben_frei:
			a *= 1.0 - smoothstep(verblassen_ab, 1.0, float(i) / abschnitte)
		farben.append(Color(farbe, a))
		rand.append(Color(farbe, a * schein))
	if schein > 0.0:
		draw_polyline_colors(linie, rand, dicke + 2.0)
	# -1 zeichnet die feinste Linie, die das Bild hergibt. Ohne feineres Bild ist das ein Spielpixel.
	var fein := hauchduenn or (Bild.feinheit == 1 and dicke <= 1.0)
	# Auch wenn die Kamera heranfährt, bleibt er gleich breit.
	draw_polyline_colors(linie, farben, -1.0 if fein else dicke / get_canvas_transform().get_scale().x)


## Aktuelle Punkte in Weltkoordinaten, zum Beispiel für Cutscenes und Prüfungen.
func punkte() -> PackedVector2Array:
	return _p
