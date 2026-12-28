extends Node2D
## Testraum für Meilenstein 1: Stufen, Schräge, Stamm zum Ducken, Kante zum Hochziehen.

## Mit + und - ändert man hier die Zähigkeit.
const SCHRITT := 0.1

@onready var hauptperson: Hauptperson = $Hauptperson
@onready var kamera: Kamera = $Kamera


func _ready() -> void:
	kamera.ziel = hauptperson
	kamera.springen()


func _unhandled_key_input(event: InputEvent) -> void:
	if not event.is_pressed():
		return
	match (event as InputEventKey).physical_keycode:
		KEY_KP_ADD, KEY_BRACKETRIGHT:
			hauptperson.zaehigkeit = minf(1.0, hauptperson.zaehigkeit + SCHRITT)
		KEY_KP_SUBTRACT, KEY_SLASH:
			hauptperson.zaehigkeit = maxf(0.0, hauptperson.zaehigkeit - SCHRITT)
