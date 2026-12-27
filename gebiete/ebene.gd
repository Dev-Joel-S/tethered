@tool
class_name Ebene
extends Parallax2D
## Hintergrund- oder Vordergrundebene. Silhouetten bekommen ihre Farbe aus der Palette des Gebiets.

enum Rolle { EIGENE_FARBE, FERN, MITTEL, NAH, VORDERGRUND }

## Zeile im Bild, die auf Bodenhöhe liegt.
const BODENZEILE := 300.0

@export var textur: Texture2D:
	set(wert):
		textur = wert
		_aufbauen()
@export var rolle := Rolle.MITTEL
## Verschiebt die Ebene waagerecht und senkrecht.
@export var versatz := Vector2.ZERO:
	set(wert):
		versatz = wert
		_aufbauen()
@export var bodenhoehe := 200.0
@export var wiederholen := true

var _bild: Sprite2D


func _ready() -> void:
	_aufbauen()


func _aufbauen() -> void:
	if not is_inside_tree() or textur == null:
		return
	if _bild == null:
		_bild = Sprite2D.new()
		_bild.centered = false
		add_child(_bild)
	_bild.texture = textur
	_bild.position = Vector2(0.0, bodenhoehe - BODENZEILE) + versatz
	if wiederholen:
		repeat_size = Vector2(textur.get_width(), 0.0)
		repeat_times = 1 + ceili(960.0 / textur.get_width())


func einfaerben(palette: Palette) -> void:
	match rolle:
		Rolle.FERN: modulate = palette.fern
		Rolle.MITTEL: modulate = palette.mittel
		Rolle.NAH: modulate = palette.nah
		Rolle.VORDERGRUND: modulate = palette.vordergrund
