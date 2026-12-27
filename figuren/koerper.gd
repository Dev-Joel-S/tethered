@tool
class_name Koerper
extends AnimatedSprite2D
## Sprite einer Figur. Kennt für jedes Bild die Lage von Kopf und Hand.

@export var blattname := "held":
	set(wert):
		blattname = wert
		_laden()

var blatt: Blatt


func _init() -> void:
	centered = false


func _ready() -> void:
	_laden()


func _laden() -> void:
	if blattname.is_empty() or not ResourceLoader.exists(Blatt.ORDNER + blattname + ".png"):
		return
	blatt = Blatt.lade(blattname)
	sprite_frames = blatt.bilder
	offset = blatt.versatz
	if blatt.hat(&"stehen"):
		play(&"stehen")
	else:
		play(blatt.bilder.get_animation_names()[0])


func zeige(bewegung: StringName, tempo := 1.0) -> void:
	speed_scale = tempo
	if animation != bewegung or (not is_playing() and blatt.bilder.get_animation_loop(bewegung)):
		play(bewegung)


## Startet eine Bewegung von vorn, auch wenn sie schon läuft.
func spiele_neu(bewegung: StringName, tempo := 1.0) -> void:
	speed_scale = tempo
	stop()
	play(bewegung)


func kopf() -> Vector2:
	return blatt.punkt("kopf", animation, frame, flip_h) * scale.abs()


func hand() -> Vector2:
	return blatt.punkt("hand", animation, frame, flip_h) * scale.abs()
