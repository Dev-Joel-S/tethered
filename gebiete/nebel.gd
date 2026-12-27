class_name Nebel
extends ColorRect
## Nebelschicht, die mit der Kamera wandert.

@export_range(0.0, 1.0) var dichte := 0.4
## Wie stark der Nebel an der Kamerabewegung vorbeizieht.
@export var tiefe := 0.5
@export var tempo := 0.008
@export_range(0.0, 1.0) var beginn := 0.25
@export_range(0.0, 1.0) var voll := 0.8
@export_range(0.0, 1.0) var ueberall := 0.0
## Eigene Farbe statt der Nebelfarbe der Palette.
@export var eigene_farbe := false

const SHADER := preload("res://gebiete/shader/nebel.gdshader")
const RAUSCHEN := preload("res://assets/grafik/rauschen.png")

var _m: ShaderMaterial


func _ready() -> void:
	process_physics_priority = 110
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	size = Vector2(480, 270)
	_m = ShaderMaterial.new()
	_m.shader = SHADER
	_m.set_shader_parameter("rauschen", RAUSCHEN)
	_m.set_shader_parameter("tempo", tempo)
	_m.set_shader_parameter("beginn", beginn)
	_m.set_shader_parameter("voll", voll)
	_m.set_shader_parameter("ueberall", ueberall)
	material = _m
	if eigene_farbe:
		_m.set_shader_parameter("farbe", color)
	_physics_process(0.0)


func einfaerben(palette: Palette) -> void:
	if not eigene_farbe:
		_m.set_shader_parameter("farbe", palette.nebel)


func _physics_process(_delta: float) -> void:
	var kamera := get_viewport().get_camera_2d()
	if kamera == null:
		return
	var ecke := kamera.global_position - Vector2(240, 135)
	global_position = ecke
	visible = dichte > 0.01
	_m.set_shader_parameter("dichte", dichte)
	_m.set_shader_parameter("versatz", (ecke * tiefe).round())
