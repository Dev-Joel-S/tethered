class_name Umstossbar
extends RigidBody2D
## Loser Gegenstand, der umfallen und wegfliegen kann. Der Ursprung liegt unten in der Mitte.
## Der Held läuft daran vorbei, nur Stöße von außen bewegen ihn.

@export var textur: Texture2D
@export var ton := "blech"

var umgestossen := false

var _laut := 0.0


func _ready() -> void:
	add_to_group("schlagziel")
	collision_layer = 4
	collision_mask = 5
	contact_monitor = true
	max_contacts_reported = 2
	center_of_mass_mode = RigidBody2D.CENTER_OF_MASS_MODE_CUSTOM
	center_of_mass = Vector2(0.0, -textur.get_height() * 0.45)
	mass = 1.0
	var kasten := RectangleShape2D.new()
	kasten.size = Vector2(textur.get_width() - 2.0, textur.get_height())
	var form := CollisionShape2D.new()
	form.shape = kasten
	form.position.y = -textur.get_height() / 2.0
	add_child(form)
	var bild := Sprite2D.new()
	bild.texture = textur
	bild.offset.y = -textur.get_height() / 2.0
	add_child(bild)
	body_entered.connect(_aufschlag)


func umstossen(richtung: float, wucht := 1.0) -> void:
	umgestossen = true
	var hoch := randf_range(70.0, 150.0) * wucht
	apply_impulse(Vector2(signf(richtung) * randf_range(90.0, 160.0) * wucht, -hoch), Vector2(0.0, -textur.get_height() * 0.85))
	angular_velocity += signf(richtung) * randf_range(3.0, 8.0) * wucht
	_laut = 1.0
	Klang.spiele(ton, -4.0, randf_range(0.85, 1.15))


func _aufschlag(_koerper: Node) -> void:
	var v := linear_velocity.length()
	if umgestossen and v > 40.0 and _laut > 0.15:
		Klang.spiele(ton, linear_to_db(clampf(v / 260.0, 0.05, 0.6) * _laut), randf_range(0.9, 1.3))
		_laut *= 0.55
