extends Node2D
## Testraum für Gespräche. Antworten mit hoch/runter wählen, E oder Enter bestätigt.


func _enter_tree() -> void:
	Spielstand.frei = true


func _ready() -> void:
	var kamera: Kamera = $Kamera
	kamera.ziel = $Hauptperson
	kamera.springen()


func _exit_tree() -> void:
	Dialog.abbrechen()
