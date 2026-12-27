@tool
class_name Boden
extends StaticBody2D
## Begehbarer Boden. Die Oberkante ist eine Linie von links nach rechts.

enum Kante { GLATT, GRAS, SCHUTT, PFLASTER }

@export var profil := PackedVector2Array([Vector2(0, 0), Vector2(480, 0)]):
	set(wert):
		profil = wert
		_neu()
@export var tiefe := 260.0:
	set(wert):
		tiefe = wert
		_neu()
@export var farbe := Color(0.06, 0.075, 0.095):
	set(wert):
		farbe = wert
		queue_redraw()
@export var licht := Color(0.2, 0.24, 0.28):
	set(wert):
		licht = wert
		queue_redraw()
@export var kante := Kante.GLATT:
	set(wert):
		kante = wert
		queue_redraw()
@export var saat := 1:
	set(wert):
		saat = wert
		queue_redraw()


func _ready() -> void:
	collision_layer = 1
	collision_mask = 0
	_neu()


func _umriss() -> PackedVector2Array:
	var p := profil.duplicate()
	var unten := -INF
	for q in profil:
		unten = maxf(unten, q.y)
	p.append(Vector2(profil[profil.size() - 1].x, unten + tiefe))
	p.append(Vector2(profil[0].x, unten + tiefe))
	return p


func _neu() -> void:
	queue_redraw()
	if not is_inside_tree() or profil.size() < 2:
		return
	var form := get_node_or_null("Form") as CollisionPolygon2D
	if form == null:
		form = CollisionPolygon2D.new()
		form.name = "Form"
		add_child(form)
	form.polygon = _umriss()


## Höhe der Oberkante an einer Stelle (Weltkoordinaten).
func hoehe_bei(x: float) -> float:
	var lx := x - global_position.x
	for i in range(profil.size() - 1):
		var a := profil[i]
		var b := profil[i + 1]
		if lx >= a.x and lx <= b.x and b.x > a.x:
			return global_position.y + lerpf(a.y, b.y, (lx - a.x) / (b.x - a.x))
	return global_position.y + (profil[0].y if lx < profil[0].x else profil[profil.size() - 1].y)


func _draw() -> void:
	if profil.size() < 2:
		return
	draw_colored_polygon(_umriss(), farbe)
	var zufall := RandomNumberGenerator.new()
	zufall.seed = saat
	var linien := PackedVector2Array()
	var farben := PackedColorArray()
	for i in range(profil.size() - 1):
		var a := profil[i]
		var b := profil[i + 1]
		if b.x - a.x < 1.0:
			continue
		var x := ceilf(a.x)
		while x < b.x:
			var y := roundf(lerpf(a.y, b.y, (x - a.x) / (b.x - a.x)))
			_spalte(x, y, zufall, linien, farben)
			x += 1.0
	if linien.size() > 0:
		draw_multiline_colors(linien, farben)


func _spalte(x: float, y: float, zufall: RandomNumberGenerator, linien: PackedVector2Array, farben: PackedColorArray) -> void:
	var px := x + 0.5
	var hell := farbe.lerp(licht, 0.55)
	match kante:
		Kante.GRAS:
			var h := 1.0 + absf(sin(x * 0.37 + saat) * 1.6 + sin(x * 0.11) * 1.4) + zufall.randf() * 2.2
			if zufall.randf() < 0.035:
				h += zufall.randf_range(3.0, 7.0)
			linien.append_array([Vector2(px, y + 1.0), Vector2(px, y - h)])
			farben.append(farbe.lerp(licht, zufall.randf() * 0.28))
		Kante.SCHUTT:
			var h := 0.0 if zufall.randf() < 0.7 else zufall.randf_range(1.0, 2.6)
			linien.append_array([Vector2(px, y + 1.0), Vector2(px, y - h)])
			farben.append(farbe.lerp(licht, 0.2 + zufall.randf() * 0.4))
		Kante.PFLASTER:
			var fuge := int(x) % 14 == 0
			linien.append_array([Vector2(px, y + (1.0 if fuge else 0.0)), Vector2(px, y + 2.0)])
			farben.append(farbe if fuge else hell)
			if int(x + 7) % 14 == 0:
				linien.append_array([Vector2(px, y + 7.0), Vector2(px, y + 12.0)])
				farben.append(farbe.darkened(0.25))
		_:
			linien.append_array([Vector2(px, y), Vector2(px, y + 1.0)])
			farben.append(hell)
	if zufall.randf() < 0.05:
		var t := zufall.randf_range(5.0, 60.0)
		linien.append_array([Vector2(px, y + t), Vector2(px + zufall.randf_range(1.0, 5.0), y + t)])
		farben.append(farbe.lerp(licht, 0.12))
