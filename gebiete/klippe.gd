class_name Klippe
extends Node2D
## Die Klippe. Der Ursprung liegt genau auf der Kante.
## Der Held rutscht ab, hängt an der Kante, greift nach dem Ast, und der Ast bricht.

signal abgestuerzt

enum Lage { RUHE, RUTSCHT, HAENGT, AM_AST, VORBEI }

## So lange muss man ziehen, bis der Ast nachgibt.
@export var ziehdauer := 2.8

var lage := Lage.RUHE
var _held: Held
var _kamera: Kamera
var _zug := 0.0
var _knarr := 0
var _haengezeit := 0.0
var _haengeplatz := Vector2.ZERO

@onready var ast: Node2D = $Ast
@onready var _ast_bild: Sprite2D = $Ast/Bild
@onready var _abgrund: Polygon2D = $Abgrund


func _ready() -> void:
	($Rutschstelle as Area2D).body_entered.connect(_bei_betreten)


func einfaerben(palette: Palette) -> void:
	var f := palette.nebel
	_abgrund.vertex_colors = PackedColorArray([Color(f, 0.0), f, f, f, f, Color(f, 0.0)])
	($Tiefe as Sprite2D).modulate = f.lerp(palette.fern, 0.6)
	for k in $Nebelbank.get_children():
		(k as Sprite2D).self_modulate = Color(f, 0.92)


func _bei_betreten(koerper: Node2D) -> void:
	if lage != Lage.RUHE or not koerper is Held:
		return
	_held = koerper
	_kamera = get_viewport().get_camera_2d()
	_abrutschen()


func _abrutschen() -> void:
	lage = Lage.RUTSCHT
	_held.fuehren()
	_held.blick = 1.0
	_held.koerper.zeige(&"rutschen")
	Klang.spiele("schritt_kies", -2.0, 0.8)
	Klang.spiele("holz_splittern", -18.0, 0.6)
	_kamera.wackeln(2.0, 0.5)
	_kamera.schaue_auf(global_position + Vector2(28, 26), 1.0, 1.4)
	($Steine as CPUParticles2D).restart()
	create_tween().tween_property($Nebelbank, "modulate:a", 0.0, 2.2)
	var t := create_tween()
	t.tween_property(_held, "global_position", global_position + Vector2(-4, 1), 0.55).set_ease(Tween.EASE_IN).set_trans(Tween.TRANS_QUAD)
	t.tween_property(_held, "global_position", global_position + Vector2(9, 24), 0.2).set_ease(Tween.EASE_IN)
	await t.finished
	_held.haengen_an(global_position, -1.0)
	_held.zustand = Held.Zustand.GEFUEHRT
	_haengeplatz = _held.global_position
	_kamera.wackeln(3.0, 0.35)
	Klang.spiele("landung", -4.0, 0.8)
	Klang.umgebung("klippe_schleife", 1.5)
	lage = Lage.HAENGT


func _physics_process(delta: float) -> void:
	match lage:
		Lage.HAENGT:
			_haengezeit += delta
			_held.koerper.zeige(&"haengen")
			# Der Ast wippt über ihm, mehr Hinweis gibt es nicht.
			ast.rotation = sin(_haengezeit * 2.4) * 0.03
			if fmod(_haengezeit, 3.0) < delta:
				Klang.spiele("ast_knarren", -20.0, 1.3, 0.1)
			if _haengezeit > 0.7 and _zieht():
				lage = Lage.AM_AST
				Klang.spiele("greifen", -5.0)
		Lage.AM_AST:
			_am_ast(delta)


func _zieht() -> bool:
	return Input.is_action_pressed("hochziehen") or Input.is_action_pressed("springen")


func _am_ast(delta: float) -> void:
	if _zieht():
		_zug += delta / ziehdauer
	else:
		_zug = maxf(0.08, _zug - delta * 0.35)
	var t := clampf(_zug, 0.0, 1.0)
	if t < 0.22:
		_held.koerper.zeige(&"ast")
	else:
		_held.koerper.zeige(&"zug", 0.0)
		_held.koerper.frame = clampi(int((t - 0.22) / 0.78 * 6.0), 0, 5)
	var zittern := sin(Time.get_ticks_msec() * 0.05) * t * 0.6
	_held.global_position = _haengeplatz + Vector2(3.0 * smoothstep(0.0, 0.25, t) + zittern, -13.0 * smoothstep(0.05, 1.0, t))
	ast.rotation = 0.02 + 0.2 * t + zittern * 0.01
	if _zug > [0.12, 0.4, 0.65, 0.85, 9.0][_knarr]:
		_knarr += 1
		Klang.spiele("ast_knarren", -9.0 + 2.0 * _knarr, 1.0 + 0.08 * _knarr, 0.05)
		_kamera.wackeln(0.6 * _knarr, 0.25)
		($Laub as CPUParticles2D).restart()
	if _zug >= 1.0:
		_brechen()


func _brechen() -> void:
	lage = Lage.VORBEI
	Klang.spiele("ast_bruch", 0.0)
	_kamera.wackeln(5.0, 0.4)
	_ast_bild.texture = preload("res://assets/grafik/wald/ast_bruch.png")
	ast.rotation = 0.0
	var stueck := $AstStueck as Sprite2D
	stueck.show()
	_held.koerper.zeige(&"fall")
	var t := create_tween().set_parallel().set_ease(Tween.EASE_IN).set_trans(Tween.TRANS_QUAD)
	t.tween_property(_held, "global_position:y", _held.global_position.y + 170.0, 0.62)
	t.tween_property(stueck, "position:y", stueck.position.y + 190.0, 0.62)
	t.tween_property(stueck, "rotation", 1.1, 0.62)
	await get_tree().create_timer(0.34, false).timeout
	abgestuerzt.emit()
