class_name Pause
extends CanvasLayer
## Schlichtes Pausemenü.

signal beenden_gewaehlt

var _wahl := 0

@onready var _eintraege: Array[Label] = [$Mitte/Weiter, $Mitte/Beenden]


func _ready() -> void:
	process_mode = Node.PROCESS_MODE_ALWAYS
	hide()


func oeffnen() -> void:
	_wahl = 0
	_zeigen()
	show()
	get_tree().paused = true


func schliessen() -> void:
	hide()
	get_tree().paused = false


func _input(event: InputEvent) -> void:
	if not visible:
		return
	if event.is_action_pressed("pause"):
		schliessen()
	elif event.is_action_pressed("auswahl_hoch") or event.is_action_pressed("auswahl_runter"):
		_wahl = 1 - _wahl
		_zeigen()
		Klang.spiele("auswahl", -14.0)
	elif event.is_action_pressed("bestaetigen"):
		if _wahl == 0:
			schliessen()
		else:
			beenden_gewaehlt.emit()
	elif event.is_action("vollbild"):
		return
	get_viewport().set_input_as_handled()


func _zeigen() -> void:
	for i in _eintraege.size():
		_eintraege[i].modulate = Color(0.92, 0.95, 0.97) if i == _wahl else Color(0.45, 0.5, 0.55)
