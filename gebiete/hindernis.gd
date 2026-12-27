@tool
class_name Hindernis
extends StaticBody2D
## Fester Gegenstand mit Bild. Der Ursprung liegt unten in der Mitte.

@export var textur: Texture2D:
	set(wert):
		textur = wert
		queue_redraw()
## Feste Rechtecke, gemessen vom Ursprung aus.
@export var formen: Array[Rect2] = []:
	set(wert):
		formen = wert
		queue_redraw()
@export var einweg := false
@export var tonung := Color.WHITE:
	set(wert):
		tonung = wert
		queue_redraw()


func _ready() -> void:
	collision_layer = 1
	collision_mask = 0
	if Engine.is_editor_hint():
		return
	for r in formen:
		var f := CollisionShape2D.new()
		var kasten := RectangleShape2D.new()
		kasten.size = r.size
		f.shape = kasten
		f.position = r.get_center()
		f.one_way_collision = einweg
		add_child(f)


func _draw() -> void:
	if textur != null:
		draw_texture(textur, Vector2(-floorf(textur.get_width() / 2.0), -textur.get_height()), tonung)
	else:
		for r in formen:
			draw_rect(r, Color(0.1, 0.12, 0.15) * tonung)
	if Engine.is_editor_hint():
		for r in formen:
			draw_rect(r, Color(0.3, 0.9, 1.0, 0.5), false, 1.0)
