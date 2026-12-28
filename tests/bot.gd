class_name Bot
extends Node
## Spielt mit simulierten Eingaben: läuft nach rechts, springt, duckt sich, zieht sich hoch, antwortet.
## In der Stadt schaut er sich erst links und dann rechts alles an und geht zuletzt die Treppe hoch. Am zweiten
## Abend steht er von der Bank auf und geht über die Terrasse weiter. Im Neubau holt er die Steine für den Aufzug.

## Was welches Gerät für eine Aktion schickt: eine Taste (Zahl), ein Knopf ("b0") oder eine Achse ("a1+").
const GERAETE := {
	"wasd": {
		"links": KEY_A, "rechts": KEY_D, "springen": KEY_SPACE, "ducken": KEY_S, "hochziehen": KEY_W,
		"auswahl_runter": KEY_S, "bestaetigen": KEY_E,
	},
	"pfeile": {
		"links": KEY_LEFT, "rechts": KEY_RIGHT, "springen": KEY_SPACE, "ducken": KEY_DOWN, "hochziehen": KEY_UP,
		"auswahl_runter": KEY_DOWN, "bestaetigen": KEY_ENTER,
	},
	"kreuz": {
		"links": "b13", "rechts": "b14", "springen": "b0", "ducken": "b12", "hochziehen": "b2",
		"auswahl_runter": "b12", "bestaetigen": "b0",
	},
	"stick": {
		"links": "a0-", "rechts": "a0+", "springen": "b0", "ducken": "a1+", "hochziehen": "a1-",
		"auswahl_runter": "a1+", "bestaetigen": "b0",
	},
}

## "erste", "letzte", "schweigen" oder "zufall"
var antwortart := "zufall"
## Leer löst die Aktionen direkt aus. Sonst schickt der Bot echte Tasten oder Gamepad-Ereignisse, siehe GERAETE.
var geraet := ""
var aktiv := true

var _takt := 0
var _sprung_rest := 0
var _denkpause := 0
var _ziel_zeile := -1
## Läuft in der Stadt ohne Plan herum wie jemand, der sich umschaut.
var bummelt := false

var _abschnitt := 0
var _richtung := 1
var _noch := 0
var _bilder_davor := 0
## Welche Aktionen er gerade drückt.
var _gedrueckt := {}


func _physics_process(_delta: float) -> void:
	_takt += 1
	var held := get_tree().get_first_node_in_group("held") as Held
	if held == null or not aktiv:
		alles_los()
		return
	if bummelt and _bummeln(held):
		return
	if Dialog.laeuft() and not Dialog.pausiert:
		_laufe(0)
		_setze("hochziehen", false)
		_antworten()
		return
	_setze("bestaetigen", false)
	var gebiet := held.get_node_or_null("../..") as Gebiet
	if gebiet != null and gebiet.has_node("Welt/Aufzug"):
		_neubau(gebiet, held)
		return
	if gebiet != null and gebiet.einstieg in ["wieder", "terrasse"]:
		var fuss := (gebiet.get_node("Welt/Treppe") as Treppe).global_position.x - held.global_position.x
		_setze("springen", false)
		_setze("ducken", false)
		if held.zustand == Held.FREI and held.global_position.y > 199.0:
			# Er ist heruntergelaufen und muss die Treppe wieder hinauf.
			_laufe(1 if fuss > -4.0 else -1)
			_setze("hochziehen", absf(fuss) < 12.0)
			return
		_laufe(1 if held.zustand == Held.FREI or _takt % 40 < 5 else 0)
		_setze("hochziehen", false)
		return
	if gebiet != null and gebiet.frei:
		_stadt(gebiet, held)
		return
	_abschnitt = 0
	_setze("links", false)
	_setze("rechts", true)
	_setze("hochziehen", held.zustand == Held.HAENGT or held.zustand == Held.GEFUEHRT)
	if held.zustand != Held.FREI:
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


## Erst nach links bis ans Wasser, dann nach rechts bis hinter die Fundstücke, dann die Treppe hoch zur Bank.
func _stadt(gebiet: Gebiet, held: Held) -> void:
	var x := held.global_position.x
	var treppe := gebiet.get_node("Welt/Treppe") as Treppe
	var bank := gebiet.get_node("Welt/BankOben") as Node2D
	var vor := _etwas_vor_ihm(held)
	if vor != null:
		_bilder_davor += 1
		_laufe(0)
		_setze("hochziehen", vor.anlass == 2 and _takt % 30 < 2)
		return
	_bilder_davor = 0
	if _abschnitt == 0:
		_laufe(-1)
		_setze("hochziehen", false)
		if x < gebiet.links + 18.0:
			_abschnitt = 1
	elif _abschnitt == 1:
		_laufe(1)
		_setze("hochziehen", false)
		if x > 2950.0:
			_abschnitt = 2
	elif treppe.drauf:
		var da := held.global_position.distance_to(bank.global_position) < 12.0
		_laufe(0 if da else 1)
		_setze("hochziehen", da and _takt % 20 < 2)
	else:
		var weg := treppe.global_position.x - x
		_laufe(0 if absf(weg) < 8.0 and not treppe.offen else (1 if weg > -4.0 else -1))
		_setze("hochziehen", treppe.offen and absf(weg) < 12.0)


## Schaut sich alles an, legt Steine in den Korb, bis es reicht, und fährt hoch.
func _neubau(gebiet: Gebiet, held: Held) -> void:
	_setze("springen", false)
	_setze("ducken", false)
	_setze("hochziehen", held.zustand == Held.HAENGT)
	if held.zustand != Held.FREI:
		return
	var vor := _etwas_vor_ihm(held)
	if vor != null and gebiet.verlassen == false:
		_bilder_davor += 1
		_laufe(0)
		_setze("hochziehen", vor.anlass == 2 and _takt % 30 < 2)
		return
	_bilder_davor = 0
	var aufzug := gebiet.get_node("Welt/Aufzug") as Aufzug
	var x := held.global_position.x
	var korb := aufzug.global_position.x - 48.0
	var ziel := INF
	# Steht er unten und sie ist oben, holt er sie.
	if aufzug.stand > 0.0 and held.global_position.y > 180.0 and x > aufzug.global_position.x - 50.0 and x < aufzug.global_position.x + 32.0:
		_laufe(1 if x < aufzug.global_position.x - 24.0 else 0)
		_setze("hochziehen", _takt % 30 < 2)
		return
	var stein := aufzug.naechster_stein()
	var tiefer := false
	if x < aufzug.global_position.x + 32.0 and x > minf(stein.x, aufzug.global_position.x) - 60.0:
		if aufzug.traegt_stein():
			ziel = korb
		elif aufzug.steine_im_korb() < 3:
			ziel = stein.x
			# Liegt er unten an der Wand, muss er zu ihm hinunter.
			tiefer = stein.y > 180.0 and stein.x > aufzug.global_position.x - 62.0 and held.global_position.y < 160.0
			if tiefer:
				ziel = maxf(ziel, aufzug.global_position.x - 40.0)
		elif aufzug.stand < aufzug.hoehe:
			ziel = aufzug.global_position.x
	if ziel == INF:
		_laufe(1)
		return
	var weg := ziel - x
	var da := absf(weg) < 6.0 and not tiefer
	# Auf der Bühne wartet er, bis sie steht.
	if aufzug.stand > 0.0 and aufzug.auf_der_buehne():
		_laufe(0)
		return
	_laufe(0 if da else (1 if weg > 0.0 else -1))
	# Aus dem Schacht kommt er nur mit einem Sprung an die Kante.
	_setze("springen", weg < 0.0 and x > aufzug.global_position.x - 50.0 and held.global_position.y > 190.0 and _takt % 40 < 20)
	_setze("hochziehen", da and _takt % 30 < 2)


## Dreht um, bleibt stehen, springt, duckt sich, greift nach allem und läuft auch aus Gesprächen weg.
func _bummeln(held: Held) -> bool:
	var gebiet := held.get_node_or_null("../..") as Gebiet
	if gebiet == null or not gebiet.frei or held.zustand != Held.FREI:
		return false
	_noch -= 1
	if _noch <= 0:
		_noch = randi_range(20, 420)
		_richtung = [-1, -1, 0, 1, 1][randi() % 5]
	if Dialog.laeuft() and not Dialog.pausiert and _richtung == 0:
		return false
	_setze("bestaetigen", false)
	_setze("auswahl_runter", false)
	_laufe(_richtung)
	_setze("springen", randf() < (0.9 if Input.is_action_pressed("springen") else 0.01))
	_setze("ducken", randf() < (0.95 if Input.is_action_pressed("ducken") else 0.003))
	_setze("hochziehen", randf() < (0.8 if Input.is_action_pressed("hochziehen") else 0.02))
	return true


## Eine Kleinigkeit, für die er stehen bleiben oder zugreifen muss. Nach einer Weile gibt er auf.
func _etwas_vor_ihm(held: Held) -> Kleinigkeit:
	if _bilder_davor > 400 or held.zustand != Held.FREI:
		return null
	for n in get_tree().get_nodes_in_group("entdeckung"):
		var k := n as Kleinigkeit
		if k == null or k.entdeckt or k.anlass == 0:
			continue
		var weg := k.abstand()
		if absf(weg.x) < minf(k.weite - 5.0, 10.0) and absf(weg.y) < 20.0:
			return k
	return null


func _laufe(richtung: int) -> void:
	_setze("links", richtung < 0)
	_setze("rechts", richtung > 0)


## Lässt sich kurz Zeit, wählt dann nach antwortart und bestätigt.
func _antworten() -> void:
	var anzahl: int = Dialog.offene_antworten()
	_setze("auswahl_runter", false)
	_setze("bestaetigen", false)
	if anzahl == 0:
		_denkpause = 0
		_ziel_zeile = -1
		return
	if _ziel_zeile < 0:
		match antwortart:
			"erste": _ziel_zeile = 0
			"letzte": _ziel_zeile = anzahl - 2
			"schweigen": _ziel_zeile = anzahl - 1
			_: _ziel_zeile = randi() % anzahl
	_denkpause += 1
	if _denkpause < 40 or _denkpause % 8 != 0:
		return
	if Dialog.gewaehlte_zeile() == _ziel_zeile:
		_setze("bestaetigen", true)
	else:
		_setze("auswahl_runter", true)


func _belegt(held: Held, hoehe: float, weite: float) -> bool:
	var von := held.global_position + Vector2(0, hoehe)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(weite, 0), 1, [held.get_rid()])
	var treffer := held.get_world_2d().direct_space_state.intersect_ray(frage)
	if treffer.is_empty():
		return false
	# Was sich noch schieben lässt, wird geschoben und nicht übersprungen.
	var last := treffer["collider"] as Schiebbar
	return (last == null or not last.frei(1.0)) and absf((treffer["normal"] as Vector2).x) > 0.75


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
	if not geraet.is_empty():
		if an != _gedrueckt.get(aktion, false):
			_schicke(aktion, an)
		return
	if an and not Input.is_action_pressed(aktion):
		Input.action_press(aktion)
	elif not an and Input.is_action_pressed(aktion):
		Input.action_release(aktion)


## Teilen sich zwei Aktionen eine Taste, bleibt sie unten, solange er eine davon braucht.
func _schicke(aktion: String, an: bool) -> void:
	var belegung: Dictionary = GERAETE[geraet]
	var was: Variant = belegung[aktion]
	var vorher := _braucht(belegung, was)
	_gedrueckt[aktion] = an
	var jetzt := _braucht(belegung, was)
	if was is String and (was as String).begins_with("a"):
		var achse := (was as String).left(2)
		var m := InputEventJoypadMotion.new()
		m.axis = int(achse[1]) as JoyAxis
		m.axis_value = float(_braucht(belegung, achse + "+")) - float(_braucht(belegung, achse + "-"))
		Input.parse_input_event(m)
	elif jetzt != vorher:
		if was is String:
			var k := InputEventJoypadButton.new()
			k.button_index = int((was as String).substr(1)) as JoyButton
			k.pressed = jetzt
			Input.parse_input_event(k)
		else:
			var t := InputEventKey.new()
			t.physical_keycode = was
			t.keycode = was
			t.pressed = jetzt
			Input.parse_input_event(t)


func _braucht(belegung: Dictionary, was: Variant) -> bool:
	for a: String in belegung:
		if typeof(belegung[a]) == typeof(was) and belegung[a] == was and _gedrueckt.get(a, false):
			return true
	return false


func alles_los() -> void:
	for a: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_runter", "bestaetigen"]:
		_setze(a, false)
