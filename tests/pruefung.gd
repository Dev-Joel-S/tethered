extends Node
## Automatische Prüfungen ohne Bild. Start:
## godot --headless --path . res://tests/pruefung.tscn

var _fehler := 0
var _anzahl := 0


func _ready() -> void:
	_eingaben()
	await _faden()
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


## Alle Parameter des Fadens wirken, und er bleibt stabil.
func _faden() -> void:
	var f: Faden = (load("res://faden/faden.tscn") as PackedScene).instantiate()
	add_child(f)
	f.laenge = 200.0
	pruefe(is_equal_approx(f.anker.y, -200.0), "laenge versetzt den Anker nicht")
	f.spannung = 0.0
	await _bilder(90)
	var locker := _abweichung(f)
	f.spannung = 1.0
	await _bilder(120)
	pruefe(_abweichung(f) < locker, "spannung strafft den Faden nicht")
	pruefe(f.zugkraft() == Vector2.ZERO, "ungedehnter Faden zieht")
	f.verankern(Vector2(0, -300))
	pruefe(f.zugkraft().y < 0.0 and f.dehnung() > 0.4, "gedehnter Faden zieht nicht")
	var zaehler := [0]
	f.riss_passiert.connect(func(_p: Vector2) -> void: zaehler[0] += 1)
	f.gerissen = true
	f.reissen()
	pruefe(zaehler[0] == 1, "Riss wird nicht genau einmal gemeldet")
	pruefe(f.gerissen and f.zugkraft() == Vector2.ZERO, "gerissener Faden zieht noch")
	await _bilder(120)
	for p in f.punkte():
		pruefe(p.is_finite(), "Faden ist instabil")
	f.gerissen = false
	pruefe(not f.gerissen, "Faden lässt sich nicht zurücksetzen")
	f.queue_free()


func _abweichung(f: Faden) -> float:
	var groesste := 0.0
	for p in f.punkte():
		groesste = maxf(groesste, absf(p.x - f.global_position.x))
	return groesste


func _bilder(n: int) -> void:
	for i in n:
		await get_tree().physics_frame
