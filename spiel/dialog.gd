extends CanvasLayer
## Führt Gespräche aus daten/dialoge/*.json. Der Held kann dabei weiterlaufen.
##
## Aufbau einer Datei:
##   person, haltung, stimme, stimmhoehe, start
##   rueckkehr: Sätze, wenn der Held weggelaufen war und wiederkommt
##   knoten: { name: {
##       saetze:    mehrere Fassungen desselben Satzes, eine wird gewählt
##       zoegern:   Sekunden mit Pünktchen davor
##       straff:    wahr, wenn sich beim Zögern der Faden der Figur strafft
##       weicht_aus: wahr, wenn die Figur sich dabei abwendet und ein paar Schritte weggeht
##       antworten: [{ text, weiter }]   und dazu immer   schweigen: { weiter }
##       weiter:    nächster Knoten, wenn es keine Antworten gibt
##   } }
##   Ohne antworten und ohne weiter endet das Gespräch.

signal begonnen(gespraech: String)
signal beendet(gespraech: String)
## Vorzeitig zu Ende, zum Beispiel weil jemand anderes den Helden anspricht.
signal abgebrochen(gespraech: String)

enum Phase { RUHE, LUFT, ZOEGERN, SPRICHT, NACHKLANG, WAHL, HELD_SPRICHT, HELD_NACHKLANG }

const ORDNER := "res://daten/dialoge/"
const SCHWEIGEN := "(schweigen)"
## Weiter weg pausiert das Gespräch, näher dran geht es weiter.
const WEG := 185.0
const WIEDER_DA := 120.0

var phase := Phase.RUHE
var pausiert := false
var gespraech := ""

var _daten: Dictionary = {}
var _knoten := ""
var _person: Node2D
var _held: Held
var _zeit := 0.0
var _dauer := 0.0
var _naechster := ""
var _nach_luft := ""
var _sperre := false

var _blase_person: Sprechblase
var _blase_held: Sprechblase
var _antworten: Antworten


func _ready() -> void:
	layer = 60
	process_physics_priority = 120
	_blase_person = Sprechblase.new()
	_blase_held = Sprechblase.new()
	_blase_held.grund = Color(0.1, 0.135, 0.17, 0.94)
	_blase_held.kante = Color(0.47, 0.55, 0.62, 0.9)
	_antworten = Antworten.new()
	for k: Node2D in [_blase_person, _blase_held, _antworten]:
		k.process_physics_priority = 121
		add_child(k)


func laeuft() -> bool:
	return phase != Phase.RUHE


static func lies(gespraechsname: String) -> Dictionary:
	var roh: Variant = JSON.parse_string(FileAccess.get_file_as_string(ORDNER + gespraechsname + ".json"))
	return roh if roh is Dictionary else {}


## Beginnt ein Gespräch. person braucht sprechpunkt(), rede() und anspannen(), siehe npc.gd.
func beginne(gespraechsname: String, person: Node2D) -> bool:
	if laeuft():
		if not pausiert or person == _person:
			return false
		# Von dort ist der Held weggelaufen, jetzt spricht jemand anderes.
		abbrechen()
	_daten = lies(gespraechsname)
	_held = get_tree().get_first_node_in_group("held") as Held
	if _daten.is_empty() or _held == null:
		push_error("Gespräch fehlt oder ist kaputt: " + gespraechsname)
		return false
	gespraech = gespraechsname
	_person = person
	pausiert = false
	_blase_person.figur = person
	_blase_held.figur = _held
	_antworten.figur = _held
	_blase_person.stimme = _daten.get("stimme", "")
	_blase_person.stimmhoehe = _daten.get("stimmhoehe", 1.0)
	_blase_held.stimme = "stimme_mittel"
	_blase_held.stimmhoehe = 0.88
	begonnen.emit(gespraech)
	_betrete(_daten["start"])
	return true


## Bricht ab, zum Beispiel beim Gebietswechsel.
func abbrechen() -> void:
	if laeuft():
		_schluss(false)


func _betrete(knoten: String) -> void:
	_knoten = knoten
	var k := _k()
	_person.call("rede", false)
	var dauer: float = k.get("zoegern", 0.0)
	if dauer > 0.0:
		_blase_person.zoegere()
		if k.get("straff", false):
			_person.call("anspannen", 1.0)
		_neue_phase(Phase.ZOEGERN, dauer)
	else:
		_sagen()


## Der Satz des Knotens, und was die Figur dabei tut.
func _sagen() -> void:
	var k := _k()
	if k.get("weicht_aus", false):
		_person.call("ausweichen")
	_sprich(_waehle(gespraech + "/" + _knoten, k["saetze"]))


func _k() -> Dictionary:
	return _daten["knoten"][_knoten]


## Nimmt eine Fassung, aber nie dieselbe zweimal hintereinander.
func _waehle(schluessel: String, saetze: Array) -> String:
	var letzte: String = Spielstand.letzte_saetze.get(schluessel, "")
	var offen := saetze.filter(func(s: String) -> bool: return s != letzte)
	var satz: String = (offen if not offen.is_empty() else saetze).pick_random()
	Spielstand.letzte_saetze[schluessel] = satz
	return satz


func _sprich(satz: String) -> void:
	_seiten()
	_person.call("rede", true)
	_blase_person.sprich(satz)
	_neue_phase(Phase.SPRICHT, 0.0)
	_dauer = 0.7 + satz.length() * 0.034


func _neue_phase(p: Phase, dauer: float) -> void:
	phase = p
	_zeit = 0.0
	_dauer = dauer
	_springen_sperren()


## Solange Antworten offen sind, gehören hoch, runter und Leertaste der Auswahl.
func _springen_sperren() -> void:
	if _held != null and is_instance_valid(_held):
		_held.auswahl_offen = (phase == Phase.WAHL and not pausiert) or _sperre


## Jeder spricht zur Außenseite, damit sich die Blasen nicht im Weg sind.
func _seiten() -> void:
	var rechts := 1.0 if _person.global_position.x >= _held.global_position.x else -1.0
	_blase_person.seite = rechts
	_blase_held.seite = -rechts


func _physics_process(delta: float) -> void:
	if _sperre and not Input.is_action_pressed("springen"):
		_sperre = false
	_springen_sperren()
	if phase == Phase.RUHE:
		return
	if not is_instance_valid(_held) or not is_instance_valid(_person):
		_schluss(false)
		return
	if _abstand_pruefen():
		return
	_zeit += delta
	var druck := Input.is_action_just_pressed("bestaetigen")
	var druck_ohne_sprung := druck and not Input.is_action_just_pressed("springen")
	match phase:
		Phase.LUFT:
			if _zeit >= _dauer:
				_betrete(_nach_luft)
		Phase.ZOEGERN:
			if _zeit >= _dauer:
				_person.call("anspannen", 0.0)
				_sagen()
		Phase.SPRICHT:
			if druck_ohne_sprung and _zeit > 0.15:
				_blase_person.sofort()
			if not _blase_person.schreibt():
				_person.call("rede", false)
				_neue_phase(Phase.NACHKLANG, 0.45 if _k().has("antworten") else _dauer)
		Phase.NACHKLANG:
			if _zeit >= _dauer or (druck_ohne_sprung and _zeit > 0.1):
				_nach_satz()
		Phase.WAHL:
			_wahl(druck)
		Phase.HELD_SPRICHT:
			if druck_ohne_sprung and _zeit > 0.15:
				_blase_held.sofort()
			if not _blase_held.schreibt():
				_neue_phase(Phase.HELD_NACHKLANG, _dauer)
		Phase.HELD_NACHKLANG:
			if _zeit >= _dauer or (druck_ohne_sprung and _zeit > 0.1):
				_blase_held.verschwinde()
				_blase_person.verschwinde()
				_luft(_naechster, 0.35)


func _luft(knoten: String, dauer: float) -> void:
	_nach_luft = knoten
	_neue_phase(Phase.LUFT, dauer)


func _nach_satz() -> void:
	var k := _k()
	if k.has("antworten"):
		_neue_phase(Phase.WAHL, 0.0)
		_antworten.zeige(_eintraege())
	elif k.has("weiter"):
		_luft(k["weiter"], 0.12)
	else:
		_schluss()


func _eintraege() -> PackedStringArray:
	var aus := PackedStringArray()
	for a: Dictionary in _k()["antworten"]:
		aus.append(a["text"])
	aus.append(SCHWEIGEN)
	return aus


func _wahl(druck: bool) -> void:
	if Input.is_action_just_pressed("auswahl_hoch"):
		_antworten.waehle(-1)
		Klang.spiele("auswahl", -16.0)
	elif Input.is_action_just_pressed("auswahl_runter"):
		_antworten.waehle(1)
		Klang.spiele("auswahl", -16.0)
	elif druck and _zeit > 0.25:
		_sperre = Input.is_action_pressed("springen")
		Klang.spiele("gewaehlt", -14.0)
		_antworten.verschwinde()
		var antworten: Array = _k()["antworten"]
		_seiten()
		if _antworten.wahl >= antworten.size():
			_naechster = _k()["schweigen"]["weiter"]
			_blase_person.verschwinde()
			_blase_held.zoegere()
			_neue_phase(Phase.HELD_NACHKLANG, 1.3)
		else:
			var a: Dictionary = antworten[_antworten.wahl]
			_naechster = a["weiter"]
			_blase_held.sprich(a["text"])
			_neue_phase(Phase.HELD_SPRICHT, 0.0)
			_dauer = 0.5 + String(a["text"]).length() * 0.028


## Läuft der Held weg, wartet das Gespräch. Kommt er zurück, geht es an derselben Stelle weiter.
func _abstand_pruefen() -> bool:
	var weit := absf(_held.global_position.x - _person.global_position.x)
	if not pausiert and weit > WEG:
		pausiert = true
		_blase_person.verschwinde()
		_blase_held.verschwinde()
		_antworten.verschwinde()
		_person.call("anspannen", 0.0)
		_person.call("rede", false)
		_springen_sperren()
	elif pausiert and weit < WIEDER_DA:
		pausiert = false
		if phase in [Phase.HELD_SPRICHT, Phase.HELD_NACHKLANG]:
			_luft(_naechster, 0.3)
		elif phase != Phase.LUFT:
			if _daten.has("rueckkehr"):
				_seiten()
				_person.call("rede", true)
				_blase_person.sprich(_waehle(gespraech + "/rueckkehr", _daten["rueckkehr"]))
				_luft(_knoten, 1.9)
			else:
				_luft(_knoten, 0.3)
	return pausiert


func _schluss(vollstaendig := true) -> void:
	var war := gespraech
	phase = Phase.RUHE
	gespraech = ""
	pausiert = false
	_blase_person.verschwinde()
	_blase_held.verschwinde()
	_antworten.verschwinde()
	if is_instance_valid(_person):
		_person.call("rede", false)
		_person.call("anspannen", 0.0)
	if is_instance_valid(_held):
		_held.auswahl_offen = false
	_person = null
	if vollstaendig:
		beendet.emit(war)
	else:
		abgebrochen.emit(war)


## Für Prüfungen und den Bot: die Einträge, die gerade zur Wahl stehen.
func offene_antworten() -> int:
	return _antworten.texte.size() if phase == Phase.WAHL and not pausiert else 0


func gewaehlte_zeile() -> int:
	return _antworten.wahl
