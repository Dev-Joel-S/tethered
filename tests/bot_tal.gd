class_name BotTal
extends RefCounted
## Der Weg des Bots durch das grüne Tal: Blumen, Obst, das Zicklein, die Steine im Bach, eine Nacht unter dem Baum, und
## dann nach oben. Mit „bleiben“ schläft er dreimal und geht nicht mehr weiter.

## "lauf" (hingehen), "still" (ruhig stehen, bis sie sich auf ihn setzen), "obst" (schütteln, aufheben, essen),
## "ast" (aufheben), "leg" (in die Kuhle legen), "steine" (von Stein zu Stein), "horch" (warten, bis es zurückkommt), "schlaf",
## "hoch" (Ast für Ast hinauf, dann schauen), "runter", "tauch" (x und y), "atme", "such" (das Zicklein finden), "schau".
const WEG: Array = [
	["lauf", 560.0], ["still", 820.0], ["obst", 1420.0], ["obst", 1590.0], ["obst", 1800.0], ["ast", 2226.0], ["leg", 2366.0], ["lauf", 2700.0],
	["steine", 3500.0], ["horch", 3600.0], ["lauf", 3984.0], ["hoch", 3984.0], ["runter", 4120.0], ["schlaf", 4092.0], ["lauf", 4700.0], ["tauch", 4960.0, 330.0], ["tauch", 5090.0, 372.0], ["tauch", 5262.0, 372.0], ["atme", 5262.0], ["tauch", 5300.0, 372.0],
	["tauch", 5480.0, 360.0], ["tauch", 5600.0, 300.0], ["lauf", 5960.0], ["such", 6050.0], ["obst", 6240.0], ["obst", 6410.0], ["still", 6750.0], ["lauf", 7040.0], ["lauf", 7830.0], ["lauf", 8660.0], ["schlaf", 8880.0], ["schau", 9560.0], ["lauf", 10900.0],
]

static var bleiben := false

var _bot: Bot
var _i := 0
var _noch := 0
var _tag := -1
var _satt := 0.0
var _angefangen := false
var _steht := 0


func _init(bot: Bot) -> void:
	_bot = bot


func wo() -> String:
	return "%d %s" % [_i, WEG[mini(_i, WEG.size() - 1)]]


func spiele(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	if not _angefangen:
		_angefangen = true
		while _i < WEG.size() - 1 and WEG[_i][1] < ort.x + 4.0:
			_i += 1
	if not er.steuerbar:
		_bot._drueck(0)
		return
	var ablauf := gebiet.get_node("Ablauf") as Tal
	var was: String = WEG[_i][0]
	var ziel: float = WEG[_i][1]
	var da := absf(ziel - ort.x) < 6.0
	var takt := _bot._takt % 40 < 3
	_noch += 1 if da else 0
	var fertig := false
	match was:
		"lauf":
			_hin(er, ziel)
			fertig = ort.x > ziel - 7.0
		"still":
			_hin(er, ziel)
			fertig = _noch > 500
		"horch":
			_hin(er, ziel)
			fertig = _noch > 60 and (gebiet.get_node("Welt/Klangsteine") as Klangsteine).antworten > 0 or _noch > 1500
		"obst":
			var baum := _baum(gebiet, ziel)
			var liegt := baum.liegt_bei() as float
			if _satt == 0.0:
				_satt = ablauf.satt.length() + 0.001
			_hin(er, liegt if liegt > 0.0 else ziel, takt and (absf(liegt - ort.x) < 8.0 or liegt < 0.0 and da))
			fertig = ablauf.satt.length() > _satt + 0.01
		"ast":
			_hin(er, ziel, da and takt and not er.haende_voll)
			fertig = er.haende_voll or ablauf.kitz() != &"Unten"
		"leg":
			_hin(er, ziel, da and takt and er.haende_voll)
			fertig = ablauf.kitz() == &"Folgt"
		"steine":
			_steine(gebiet, er)
			fertig = ort.x > ziel - 7.0
		"schau":
			_hin(er, ziel)
			fertig = _noch > 500
		"hoch":
			# Er springt auf der Stelle, die Äste lassen ihn von unten durch.
			var oben := ort.y < -46.0
			_noch += 1 if oben else 0
			if oben:
				_bot._drueck(0)
			elif er.zustand != Hauptperson.FREI:
				_bot._drueck(0, false, false, er.zustand == Hauptperson.HAENGT)
			else:
				_bot._sprung_rest -= 1
				if er.is_on_floor() and _bot._sprung_rest < -8:
					_bot._sprung_rest = 26
				_bot._drueck(0 if absf(ziel - ort.x) < 5.0 else int(signf(ziel - ort.x)), _bot._sprung_rest > 0)
			fertig = _noch > 1100
		"runter":
			_hin(er, 4186.0 if ort.y < 200.0 else ziel)
			fertig = ort.y > 220.0 and er.is_on_floor()
		"tauch":
			var tief: float = WEG[_i][2]
			_schwimm(er, ziel, tief)
			fertig = absf(ort.x - ziel) < 9.0 and absf(ort.y - tief) < 14.0 or er.zustand == Hauptperson.FREI and ort.x > ziel
		"atme":
			_bot._drueck(0, false, false, ort.y > 330.0)
			fertig = er.luft > 0.98
		"such":
			var k := gebiet.get_node("Figuren/Kitz") as Kitz
			if k.gespielt or k.was() == &"Unten":
				fertig = true
			_hin(er, k.global_position.x if String(k.was()).begins_with("Versteckt") else ziel)
		"schlaf":
			_hin(er, ziel, da and takt)
			if _tag < 0:
				_tag = Spielstand.tag
			fertig = Spielstand.tag > _tag and not bleiben
	if fertig:
		_i = mini(_i + 1, WEG.size() - 1)
		_noch = 0
		_tag = -1
		_satt = 0.0


func _schwimm(er: Hauptperson, x: float, y: float) -> void:
	var ort := er.global_position
	if er.zustand != Hauptperson.SCHWIMMT:
		_hin(er, x)
		return
	var richtung := 0 if absf(x - ort.x) < 4.0 else int(signf(x - ort.x))
	_bot._drueck(richtung, false, ort.y < y - 1.0, ort.y > y + 3.0)


func _baum(gebiet: Gebiet, x: float) -> Obstbaum:
	for b in gebiet.get_tree().get_nodes_in_group("obstbaum"):
		if absf((b as Obstbaum).global_position.x - x) < 10.0:
			return b as Obstbaum
	return null


func _steine(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	var ziel := 3600.0
	for s in (gebiet.get_node("Welt/Klangsteine") as Klangsteine).steine:
		if s.x > ort.x + 12.0 and s.x < ziel:
			ziel = s.x
	if er.zustand != Hauptperson.FREI:
		_bot._drueck(0, false, false, er.zustand == Hauptperson.HAENGT)
		return
	_bot._sprung_rest -= 1
	if er.is_on_floor() and ziel - ort.x < 66.0 and _bot._sprung_rest < -20:
		_bot._sprung_rest = 20
	_bot._drueck(0 if absf(ziel - ort.x) < 4.0 else 1, _bot._sprung_rest > 0)


func _hin(er: Hauptperson, x: float, greift := false) -> void:
	var ort := er.global_position
	var richtung := 0 if absf(x - ort.x) < 4.0 else int(signf(x - ort.x))
	if er.zustand == Hauptperson.SCHWIMMT:
		_bot._drueck(richtung, false, false, true)
		return
	if er.zustand != Hauptperson.FREI:
		_bot._drueck(0, false, false, er.zustand == Hauptperson.HAENGT)
		return
	var davor := richtung != 0 and (_bot._belegt(er, -5.0, 15.0 * richtung) or _bot._belegt(er, -14.0, 15.0 * richtung))
	# Über die Kuhle springt er.
	var luecke := richtung == 1 and ort.x > 2362.0 and ort.x < 2380.0
	if er.is_on_floor() and (davor or luecke) and _bot._sprung_rest <= -8:
		_bot._sprung_rest = 26
	_bot._sprung_rest -= 1
	_bot._drueck(richtung, _bot._sprung_rest > 0, false, greift)
