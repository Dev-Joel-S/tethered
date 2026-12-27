class_name FadenNah
extends Node2D
## Der Faden aus nächster Nähe: gedrehte Fasern, die einzeln nachgeben, bis er reißt.

const FASERN := 9
const SCHRITT := 4.0
## Halber Abstand der beiden Enden nach dem Riss.
const LUECKE := 34.0
## So lange stehen sie sich gegenüber, bevor sie verschwinden.
const HALTEN := 1.25
const ROT_HELL := Color(0.93, 0.16, 0.18)
const ROT_TIEF := Color(0.42, 0.02, 0.06)

var spannung := 0.0

var _riss_bei := -1.0
var _zeit := 0.0
var _bruch_zeit := PackedFloat32Array()
var _bruch_y := PackedFloat32Array()
var _seite := PackedFloat32Array()


func neu(riss_bei: float) -> void:
	_riss_bei = riss_bei
	_zeit = 0.0
	_bruch_zeit.clear()
	_bruch_y.clear()
	_seite.clear()
	for i in FASERN:
		# Die letzte Faser hält bis zum Riss, die anderen geben vorher nach.
		var t := INF if riss_bei < 0.0 else riss_bei * lerpf(0.3, 0.97, pow(float(i) / (FASERN - 1), 0.7))
		if i == FASERN - 1 and riss_bei >= 0.0:
			t = riss_bei
		_bruch_zeit.append(t)
		_bruch_y.append(135.0 + randf_range(-34.0, 34.0))
		_seite.append(-1.0 if i % 2 == 0 else 1.0)


func _process(delta: float) -> void:
	if not visible:
		return
	_zeit += delta
	queue_redraw()


func _draw() -> void:
	var gerissen := _riss_bei >= 0.0 and _zeit >= _riss_bei
	var nach := _zeit - _riss_bei if gerissen else 0.0
	var zittern := sin(_zeit * 71.0) * spannung * 1.6 if not gerissen else 0.0
	var radius := lerpf(10.0, 5.5, spannung)
	var drehung := lerpf(0.085, 0.05, spannung)
	# Nach dem Riss: Die Enden schnellen auseinander, stehen einen Moment mit Abstand da
	# und verschwinden dann, das obere nach oben, das untere fällt.
	var luecke := LUECKE * (1.0 - exp(-nach * 11.0)) + 5.0 * nach
	var los := maxf(0.0, nach - HALTEN)
	for i in FASERN:
		var phase := TAU * i / FASERN
		var ab := _zeit - _bruch_zeit[i]
		if ab < 0.0:
			_faser(i, -12.0, 284.0, phase, radius, drehung, zittern, 0.0, 0.0)
			continue
		var zurueck := 16.0 * (1.0 - exp(-ab * 7.0)) + 4.0 * minf(ab, 1.5)
		# Beim Riss rücken alle Faserenden zusammen, damit zwei klare Enden bleiben.
		var fransen := _seite[i] * 3.0 + float((i * 5) % FASERN) * 2.4
		var ganz := 1.0 - exp(-nach * 11.0)
		var oben := lerpf(_bruch_y[i] - zurueck, 135.0 - luecke - fransen, ganz) - los * 260.0 - los * los * 1500.0
		var unten := lerpf(_bruch_y[i] + zurueck, 135.0 + luecke + fransen, ganz) + los * 60.0 + los * los * 700.0
		var locke := 1.0 - exp(-ab * 9.0)
		if oben > -30.0:
			_faser(i, -12.0, oben, phase, radius, drehung, zittern, locke, 1.0)
		if unten < 300.0:
			_faser(i, unten, 284.0, phase, radius, drehung, zittern, locke, -1.0)


func _faser(i: int, von: float, bis: float, phase: float, radius: float, drehung: float, zittern: float, locke: float, ende: float) -> void:
	var linie := PackedVector2Array()
	var farben := PackedColorArray()
	var y := von
	while y <= bis:
		var w := y * drehung + phase
		var x := 240.0 + zittern + sin(w) * radius
		if locke > 0.0:
			var weg := (bis - y) if ende > 0.0 else (y - von)
			x += _seite[i] * locke * 26.0 * exp(-weg / 13.0) * (0.6 + 0.4 * sin(i * 2.3))
		linie.append(Vector2(x, y))
		farben.append(ROT_TIEF.lerp(ROT_HELL, 0.5 + 0.5 * cos(w)))
		y += SCHRITT
	if linie.size() >= 2:
		draw_polyline_colors(linie, farben, 2.0)
