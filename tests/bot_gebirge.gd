class_name BotGebirge
extends RefCounted
## Der Weg des Bots über das Gebirge. Ein Punkt ist eine Stelle (x) und was er dort tut.

## "lauf" (hingehen), "warm" (bleiben, bis ihm warm ist), "holz" (aufheben), "leg" (auf die Feuerstelle legen),
## "funken" (Feuer machen), "still" (im Sturm stehen bleiben), "rutsch" (geduckt den Hang hinunter), "schau" (ein paar Sekunden stehen).
const WEG: Array = [
	["lauf", 700.0], ["lauf", 2380.0], ["lauf", 3222.0], ["wand", 3440.0], ["lauf", 3700.0], ["warm", 3700.0], ["lauf", 4700.0], ["still", 5290.0],
	["holz", 5950.0], ["leg", 6250.0], ["funken", 6250.0], ["warm", 6236.0], ["schlaf", 6130.0], ["stock", 6302.0], ["zuend", 6262.0], ["eis", 6786.0], ["eis", 7220.0], ["eis", 7754.0], ["lauf", 8300.0], ["lauf", 8650.0], ["lauf", 9020.0], ["lauf", 9110.0], ["rutsch", 9400.0],
	["lauf", 9770.0], ["warm", 9770.0], ["lauf", 10180.0], ["lauf", 10580.0], ["lauf", 11100.0], ["schau", 11100.0], ["lauf", 11290.0], ["rutsch", 11660.0],
	["lauf", 11916.0], ["rutsch", 12600.0], ["lauf", 12972.0], ["rutsch", 14050.0], ["lauf", 14900.0],
]

## Zum Ausprobieren: Bei diesem Punkt fängt er an.
static var ab := 0

var _bot: Bot
var _i := 0
var _noch := 0
var _letzter := Vector2.INF
var _runde := 0
var _steht := 0
var _tag := -1
var _wohin := Vector2.ZERO


func _init(bot: Bot) -> void:
	_bot = bot


func wo() -> String:
	return "%d %s" % [_i, WEG[mini(_i, WEG.size() - 1)]]


func spiele(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	var ablauf := gebiet.get_node("Ablauf") as Gebirge
	if _letzter == Vector2.INF or ort.distance_to(_letzter) > 90.0:
		if ablauf.runde == _runde:
			_anfangen(ort)
		_runde = ablauf.runde
	_letzter = ort
	if _i >= WEG.size() or not er.steuerbar:
		_bot._drueck(0)
		return
	if _vor_dem_vogel(gebiet, er):
		return
	var was: String = WEG[_i][0]
	var ziel: float = WEG[_i][1]
	var fertig := false
	var da := absf(ziel - ort.x) < 6.0
	_noch += 1 if da else 0
	match was:
		"lauf":
			_hin(er, ziel)
			fertig = ort.x > ziel - 7.0 and er.zustand != Hauptperson.HAENGT
		"warm":
			_hin(er, ziel)
			fertig = da and ((gebiet.get_node("Welt/Kaelte") as Kaelte).wert < 0.2 or _noch > 1500)
		"schau":
			_hin(er, ziel)
			fertig = _noch > 900
		"still":
			# Erst einmal im Kreis, wie jeder andere auch.
			_hin(er, ziel if ablauf.runde > 0 else ziel + 2000.0)
			fertig = ablauf.gefunden
		"holz":
			var platz := gebiet.get_node("Welt/Feuerplatz") as Feuerplatz
			_hin(er, ziel, da and _bot._takt % 40 < 3)
			fertig = er.haende_voll or platz.brennt()
		"leg":
			_hin(er, ziel, da and er.haende_voll and _bot._takt % 40 < 3)
			fertig = da and not er.haende_voll and _noch > 40
		"funken":
			_hin(er, ziel, da and _bot._takt % 40 < 3)
			fertig = (gebiet.get_node("Welt/Feuerplatz") as Feuerplatz).brennt()
		"schlaf":
			_hin(er, ziel, da and _bot._takt % 40 < 3)
			if _tag < 0:
				_tag = Spielstand.tag
			fertig = Spielstand.tag > _tag
			if fertig:
				_tag = -1
		"stock":
			_hin(er, ziel, da and _bot._takt % 40 < 3)
			fertig = er.haelt_stock
		"zuend":
			_hin(er, ziel, da and _bot._takt % 40 < 3)
			fertig = (gebiet.get_node("Welt/Stock1") as Stock).brennt > 0.0
		"eis":
			_hin(er, ziel)
			fertig = _noch > 30 and _offen(gebiet, ziel + 36.0)
		"wand":
			_wand(gebiet, er)
			fertig = ort.x > ziel - 7.0
		"rutsch":
			# Vor einer Spalte springt er ab.
			for kante: float in [12460.0, 13500.0]:
				if ort.x > kante - 26.0 and ort.x < kante and er.is_on_floor():
					_bot._sprung_rest = 26
			_bot._sprung_rest -= 1
			var haengt := er.zustand == Hauptperson.HAENGT
			_bot._drueck(1 if not er.is_on_floor() or absf(er.velocity.x) < 30.0 and _bot._takt % 60 < 30 else 0, _bot._sprung_rest > 0, not haengt, haengt)
			fertig = ort.x > ziel
	if fertig:
		_i += 1
		_noch = 0


func _offen(gebiet: Gebiet, x: float) -> bool:
	for w in gebiet.get_tree().get_nodes_in_group("eiswand"):
		if absf((w as Eiswand).global_position.x - x) < 12.0:
			return (w as Eiswand).getaut >= 1.0
	return true


## Von Leiste zu Leiste, immer auf die, die aus Stein sind.
func _wand(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	if not er.is_on_floor() or er.zustand != Hauptperson.FREI:
		_bot._sprung_rest -= 1
		_bot._drueck(0 if absf(_wohin.x - ort.x) < 5.0 else int(signf(_wohin.x - ort.x)), _bot._sprung_rest > 0, false, er.zustand == Hauptperson.HAENGT)
		return
	_wohin = Vector2(3450.0, -418.0)
	for n in gebiet.get_node("Welt").get_children():
		var l := n as Hindernis
		if l == null or not l.name.begins_with("Sims") or l.global_position.x < 3240.0 or l.global_position.x > 3400.0:
			continue
		var oben := l.global_position.y - 26.0
		if oben < ort.y - 6.0 and oben > _wohin.y:
			_wohin = Vector2(l.global_position.x, oben)
	# Nah genug heran, und dann springen.
	var weit := absf(_wohin.x - ort.x)
	_bot._sprung_rest -= 1
	if weit < 74.0 and _bot._sprung_rest < -14:
		_bot._sprung_rest = 26
	_bot._drueck(0 if weit < 5.0 else int(signf(_wohin.x - ort.x)), _bot._sprung_rest > 0)


func _anfangen(ort: Vector2) -> void:
	for k in WEG.size():
		if WEG[k][1] > ort.x + 4.0:
			_i = k
			return
	_i = WEG.size()


## Fällt der Schatten auf ihn, rennt er unter den nächsten Fels und wartet.
func _vor_dem_vogel(gebiet: Gebiet, er: Hauptperson) -> bool:
	var vogel := gebiet.get_node("Figuren/Vogel") as GrosserVogel
	if vogel.gefahr() <= 0.0:
		return false
	var ort := er.global_position
	if vogel.unter_etwas(ort):
		_bot._drueck(0, false, false, er.zustand == Hauptperson.HAENGT)
		return true
	var nah := INF
	var ziel := ort.x
	for d: Rect2 in vogel.deckung:
		var mitte := d.get_center().x
		if absf(mitte - ort.x) < nah:
			nah = absf(mitte - ort.x)
			ziel = mitte
	_hin(er, ziel)
	return true


func _hin(er: Hauptperson, x: float, greift := false) -> void:
	var ort := er.global_position
	var richtung := 0 if absf(x - ort.x) < 4.0 else int(signf(x - ort.x))
	if er.zustand != Hauptperson.FREI:
		_bot._drueck(0, false, false, er.zustand in [Hauptperson.HAENGT, Hauptperson.KLETTERT])
		return
	# Vor einer Wand springt er, und wo er nicht weiterkommt, auch einmal zurück.
	_steht = _steht + 1 if richtung != 0 and absf(er.velocity.x) < 6.0 else 0
	var davor := richtung != 0 and (_bot._belegt(er, -5.0, 15.0 * richtung) or _bot._belegt(er, -14.0, 15.0 * richtung) or _bot._belegt(er, -26.0, 15.0 * richtung))
	if er.is_on_floor() and (davor or _steht > 90) and _bot._sprung_rest <= -8:
		_bot._sprung_rest = 26
	_bot._sprung_rest -= 1
	if _steht > 120:
		_steht = -30
	_bot._drueck(-richtung if _steht < 0 else richtung, _bot._sprung_rest > 0, false, greift)
