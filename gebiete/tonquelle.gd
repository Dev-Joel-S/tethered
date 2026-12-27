class_name Tonquelle
extends AudioStreamPlayer2D
## Dauerton an einer Stelle der Welt. Wird leiser, je weiter das Bild davon weg ist.

## Name in assets/sounds/, mit "_schleife" am Ende.
@export var tonname := ""


func _ready() -> void:
	bus = &"Umgebung"
	stream = Klang.hole(tonname)
	add_to_group("tonquelle")
	play()


## Beim Beenden: aus und Datei loslassen.
func still() -> void:
	stop()
	stream = null
