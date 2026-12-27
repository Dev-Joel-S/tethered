extends Node
## Automatische Prüfungen ohne Bild. Start:
## godot --headless --path . res://tests/pruefung.tscn

var _fehler := 0
var _anzahl := 0


func _ready() -> void:
	_eingaben()
	print("%d Prüfungen, %d Fehler" % [_anzahl, _fehler])
	get_tree().quit(1 if _fehler > 0 else 0)


func pruefe(bedingung: bool, was: String) -> void:
	_anzahl += 1
	if not bedingung:
		_fehler += 1
		printerr("FEHLER: " + was)


## Jede Aktion braucht Tastatur und Gamepad, und echte Ereignisse müssen sie auslösen.
func _eingaben() -> void:
	for aktion: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_hoch", "auswahl_runter", "bestaetigen", "pause"]:
		var tasten := 0
		var pad := 0
		for e in InputMap.action_get_events(aktion):
			var probe: InputEvent = e.duplicate()
			probe.device = 0
			if probe is InputEventKey:
				tasten += 1
				(probe as InputEventKey).pressed = true
			elif probe is InputEventJoypadButton:
				pad += 1
				(probe as InputEventJoypadButton).pressed = true
			elif probe is InputEventJoypadMotion:
				pad += 1
			pruefe(probe.is_action_pressed(aktion), "%s reagiert nicht auf %s" % [aktion, probe.as_text()])
		pruefe(tasten > 0, aktion + " hat keine Taste")
		pruefe(pad > 0, aktion + " hat kein Gamepad")
	pruefe(InputMap.has_action("vollbild"), "vollbild fehlt")
