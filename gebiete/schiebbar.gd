class_name Schiebbar
extends StaticBody2D
## Schwerer Gegenstand auf Rädern. Geht der Held dagegen, schiebt er ihn vor sich her.
## Der Ursprung liegt unten in der Mitte.

@export var textur: Texture2D
@export var rad: Texture2D
## Stellen der Räder, von der Mitte aus.
@export var raeder: Array[float] = []
@export var form := Rect2(-24.0, -20.0, 48.0, 20.0)
## Zwischen diesen Stellen lässt er sich bewegen (x der Mitte).
@export var von := 0.0
@export var bis := 0.0
@export var tempo := 30.0
@export var ton := "karren"

var _raeder: Array[Sprite2D] = []
var _seit_ton := 99.0


func _ready() -> void:
	collision_layer = 1
	collision_mask = 0
	var kasten := RectangleShape2D.new()
	kasten.size = form.size
	var f := CollisionShape2D.new()
	f.shape = kasten
	f.position = form.get_center()
	add_child(f)
	var bild := Sprite2D.new()
	bild.texture = textur
	bild.position.y = form.position.y + textur.get_height() / 2.0
	add_child(bild)
	for x in raeder:
		var r := Sprite2D.new()
		r.texture = rad
		r.position = Vector2(x, -rad.get_height() / 2.0)
		add_child(r)
		_raeder.append(r)


## Lässt er sich in diese Richtung noch bewegen?
func frei(richtung: float) -> bool:
	return global_position.x < bis - 0.01 if richtung > 0.0 else global_position.x > von + 0.01


func schiebe(weg: float) -> void:
	var vorher := global_position.x
	global_position.x = clampf(vorher + weg, von, bis)
	var ging := global_position.x - vorher
	for r in _raeder:
		r.rotation += ging / (rad.get_height() / 2.0)
	_seit_ton += absf(ging)
	if _seit_ton > 13.0:
		_seit_ton = 0.0
		Klang.spiele(ton, -15.0, 1.0, 0.14)
