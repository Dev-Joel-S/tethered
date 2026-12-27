class_name Bot
extends Node
## Spielt mit simulierten Eingaben: läuft nach rechts, springt, duckt sich, zieht sich hoch, antwortet.

## "erste", "letzte", "schweigen" oder "zufall"
var antwortart := "zufall"
var aktiv := true

var _takt := 0
var _sprung_rest := 0
var _denkpause := 0


func _physics_process(_delta: float) -> void:
	_takt += 1
	var held := get_tree().get_first_node_in_group("held") as Held
	if held == null or not aktiv:
		alles_los()
		return
	_setze("rechts", true)
	_setze("hochziehen", held.zustand == Held.Zustand.HAENGT or held.zustand == Held.Zustand.GEFUEHRT)
	if held.zustand != Held.Zustand.FREI:
		_setze("ducken", false)
		return
	var tief_belegt := _belegt(held, -5.0, 15.0)
	var mitte_belegt := _belegt(held, -10.0, 15.0)
	var hoch_belegt := _belegt(held, -24.0, 15.0) or _belegt_ueber(held)
	_setze("ducken", hoch_belegt and not mitte_belegt)
	if held.is_on_floor() and (tief_belegt or mitte_belegt) and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_setze("springen", _sprung_rest > 0)


func _belegt(held: Held, hoehe: float, weite: float) -> bool:
	var von := held.global_position + Vector2(0, hoehe)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(weite, 0), 1, [held.get_rid()])
	var treffer := held.get_world_2d().direct_space_state.intersect_ray(frage)
	return not treffer.is_empty() and absf((treffer["normal"] as Vector2).x) > 0.75


func _belegt_ueber(held: Held) -> bool:
	if not held.geduckt:
		return false
	var von := held.global_position + Vector2(-6, -12)
	for x: float in [0.0, 6.0, 12.0]:
		var frage := PhysicsRayQueryParameters2D.create(von + Vector2(x, 0), von + Vector2(x, -15), 1, [held.get_rid()])
		if not held.get_world_2d().direct_space_state.intersect_ray(frage).is_empty():
			return true
	return false


func _setze(aktion: String, an: bool) -> void:
	if an and not Input.is_action_pressed(aktion):
		Input.action_press(aktion)
	elif not an and Input.is_action_pressed(aktion):
		Input.action_release(aktion)


func alles_los() -> void:
	for a: String in ["links", "rechts", "springen", "ducken", "hochziehen"]:
		_setze(a, false)
