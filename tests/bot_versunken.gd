class_name BotVersunken
extends RefCounted
## Der Weg des Bots durch die versunkene Stadt: eine Liste von Punkten, zu denen er läuft, klettert, schwimmt und taucht.

## Wie er zu einem Punkt kommt: "lauf" (nur x zählt), "tauch" (x und y), "dreh" (hinstellen und zugreifen),
## "wirf" (etwas ins Wasser werfen), "warte" (bis der Fisch beschäftigt ist), "rad0" (bis das Wasser umgelaufen ist).
const WEG: Array = [
	["lauf", 640.0, 0.0], ["lauf", 1030.0, 0.0], ["greif", 1118.0, 0.0], ["lauf", 1330.0, 0.0], ["leiter", 1520.0, 100.0], ["lauf", 1600.0, 0.0],
	["lauf", 1700.0, 0.0], ["lauf", 2040.0, 0.0], ["tauch", 2140.0, 332.0], ["tauch", 2320.0, 332.0], ["tauch", 2350.0, 219.0],
	["lauf", 2460.0, 0.0], ["tauch", 2600.0, 300.0], ["tauch", 2484.0, 330.0],
	# Das Amt: unten hinein, einmal quer durch und oben wieder heraus
	["tauch", 2676.0, 338.0], ["tauch", 2805.0, 338.0], ["tauch", 2805.0, 262.0], ["tauch", 2742.0, 262.0], ["tauch", 2805.0, 262.0], ["tauch", 2805.0, 336.0],
	["tauch", 3092.0, 336.0], ["tauch", 3092.0, 266.0], ["tauch", 2958.0, 264.0], ["tauch", 2940.0, 219.0], ["lauf", 3066.0, 0.0],
	["hoch", 3074.0, 156.0], ["lauf", 3170.0, 0.0],
	["ruhe", 0.0, 0.0], ["lauf", 3420.0, 0.0], ["ruhe", 0.0, 0.0], ["lauf", 3650.0, 0.0], ["ruhe", 0.0, 0.0], ["lauf", 3856.0, 0.0],
	["wirf", 0.0, 0.0], ["lauf", 3910.0, 0.0], ["satt", 0.0, 0.0], ["tauch", 4440.0, 219.0],
	# Das Lichtspielhaus: erst Luft holen, dann nah ans Loch, bis der Aal verschwindet
	["tauch", 4484.0, 399.0], ["tauch", 4580.0, 399.0], ["tauch", 4580.0, 315.0], ["hoch", 4602.0, 290.0], ["tauch", 4580.0, 399.0], ["tauch", 4700.0, 399.0],
	["tauch", 4690.0, 266.0], ["aal", 0.0, 0.0], ["tauch", 4900.0, 388.0], ["tauch", 5010.0, 388.0], ["tauch", 5014.0, 262.0], ["tauch", 5100.0, 262.0], ["tauch", 5130.0, 219.0],
	# Das Wasserwerk
	["lauf", 5330.0, 0.0], ["dreh", 5342.0, 1.0], ["tauch", 5420.0, 336.0], ["tauch", 5490.0, 334.0], ["steig", 5540.0, 139.0], ["dreh", 5580.0, 2.0],
	["tauch", 5520.0, 336.0], ["tauch", 5640.0, 334.0], ["steig", 5690.0, 115.0], ["lauf", 5792.0, 0.0],
	# Der Kanal
	["tauch", 5950.0, 395.0], ["tauch", 6180.0, 384.0], ["tauch", 6185.0, 219.0], ["atme", 0.0, 0.0], ["tauch", 6190.0, 384.0], ["tauch", 6410.0, 384.0], ["tauch", 6415.0, 219.0],
	["atme", 0.0, 0.0], ["tauch", 6420.0, 384.0], ["tauch", 6700.0, 402.0],
	# Die Markthalle: von einer Luftblase zur nächsten, mitten im Schwarm
	["tauch", 6896.0, 400.0], ["tauch", 6896.0, 270.0], ["atme", 0.0, 0.0], ["schwarm", 7420.0, 0.0], ["tauch", 7420.0, 270.0], ["atme", 0.0, 0.0],
	["schwarm", 7944.0, 0.0], ["tauch", 7944.0, 270.0], ["atme", 0.0, 0.0], ["tauch", 7950.0, 410.0], ["tauch", 8060.0, 410.0], ["tauch", 8130.0, 219.0],
	# Zu Hause
	["tauch", 8390.0, 219.0], ["tauch", 8400.0, 330.0], ["schluessel", 8444.0, 334.0], ["tauch", 8506.0, 332.0], ["tauch", 8450.0, 300.0], ["tauch", 8800.0, 290.0], ["tauch", 8830.0, 219.0], ["lauf", 9850.0, 0.0],
]

## Zum Ausprobieren: Bei diesem Punkt fängt er an.
static var ab := 0

var _bot: Bot
var _i := 0
var _noch := 0
var _letzter := Vector2.INF
var _steht := 0
var _unten_durch := 0
## Wo die Schwärme eben noch waren.
var _zug := {}


func _init(bot: Bot) -> void:
	_bot = bot


func wo() -> String:
	return "%d %s" % [_i, WEG[mini(_i, WEG.size() - 1)]]


func spiele(gebiet: Gebiet, er: Hauptperson) -> void:
	if ab > 0:
		var davor := ab - 1
		while WEG[davor][2] < 10.0 and WEG[davor][1] < 10.0:
			davor -= 1
		er.global_position = Vector2(WEG[davor][1], WEG[davor][2] if WEG[davor][2] > 10.0 else 100.0)
		_letzter = er.global_position
		_i = ab
		ab = 0
	var ort := er.global_position
	if _letzter == Vector2.INF or ort.distance_to(_letzter) > 90.0:
		_anfangen(ort)
	_letzter = ort
	if _i >= WEG.size() or not er.steuerbar:
		_bot._drueck(0, false, false, false)
		return
	var was: String = WEG[_i][0]
	var ziel := Vector2(WEG[_i][1], WEG[_i][2])
	var fertig := false
	match was:
		"lauf":
			_hin(er, ziel.x, INF)
			fertig = absf(ort.x - ziel.x) < 7.0 and er.zustand != Hauptperson.HAENGT
		"tauch":
			_hin(er, ziel.x, ziel.y)
			fertig = absf(ort.x - ziel.x) < 9.0 and absf(ort.y - ziel.y) < (3.5 if ziel.y > 390.0 else 9.0)
		"leiter":
			_hin(er, ziel.x, ziel.y)
			if absf(ort.x - ziel.x) < 9.0:
				_bot._drueck(0, false, false, true)
			fertig = ort.y < ziel.y + 8.0
		"hoch":
			# Unter der Luke warten, bis er sich an der Kante festhält
			_hin(er, ziel.x + 12.0, INF)
			if er.is_on_floor():
				_bot._setze("springen", _bot._takt % 40 < 20)
			fertig = ort.y < ziel.y + 3.0 and er.is_on_floor()
		"steig":
			_hin(er, ziel.x if ort.y > ziel.y + 7.0 else ziel.x + 60.0, ziel.y)
			fertig = ort.y < ziel.y - 24.0 and er.is_on_floor()
		"atme":
			_bot._drueck(0)
			fertig = er.luft > 0.98
		"dreh":
			var werk := gebiet.get_node("Welt/Wasserwerk") as Wasserwerk
			var da := absf(ziel.x - ort.x) < 6.0
			_bot._drueck(0 if da else int(signf(ziel.x - ort.x)), false, false, da and _bot._takt % 40 < 3 and werk.welcher != int(ziel.y))
			fertig = werk.wie_voll(int(ziel.y)) > 0.99
		"greif":
			var da := absf(ziel.x - ort.x) < 7.0
			_bot._drueck(0 if da else int(signf(ziel.x - ort.x)), false, false, da and _noch % 30 == 10)
			_noch += int(da)
			fertig = _noch > 34
		"schwarm":
			_mit_dem_schwarm(gebiet, er)
			fertig = absf(ort.x - ziel.x) < 12.0
		"ruhe":
			_bot._drueck(0)
			var fisch := gebiet.get_node("Figuren/Fisch") as LangerFisch
			fertig = fisch.was_er_tut() in ["Kreist", "Frisst"]
		"satt":
			_bot._drueck(0)
			fertig = (gebiet.get_node("Figuren/Fisch") as LangerFisch).was_er_tut() == "Frisst"
		"wirf":
			_bot._drueck(1 if er.haende_voll and _bot._takt % 60 < 8 else 0, false, false, _bot._takt % 60 in [20, 21])
			fertig = not er.haende_voll and _noch > 100
			_noch += 1
		"aal":
			_bot._drueck(0, false, ort.y < 262.0, ort.y > 270.0)
			fertig = (gebiet.get_node("Welt/Lichtspiel") as Lichtspiel).aal_ist() in ["Flieht", "Weg"]
		"schluessel":
			_hin(er, ziel.x, ziel.y)
			fertig = (gebiet.get_node("Ablauf") as Versunken).hat_schluessel
	if fertig:
		_i += 1
		_noch = 0


## Er ist gerade erst da oder woanders aufgewacht: Der nächste Punkt, der vor ihm liegt, kommt zuerst.
func _anfangen(ort: Vector2) -> void:
	for k in WEG.size():
		if WEG[k][1] > ort.x + 4.0:
			_i = k
			return
	_i = WEG.size()


## Er wartet, bis ein Schwarm nach rechts vorbeikommt, und schwimmt dann in seiner Mitte mit.
func _mit_dem_schwarm(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	for name: String in ["Zug1", "Zug2"]:
		var mitte := (gebiet.get_node("Welt/" + name) as Schwarm).mitte()
		var war: float = _zug.get(name, mitte.x)
		_zug[name] = lerpf(war, mitte.x, 0.05)
		if absf(mitte.x - ort.x) < 70.0 and mitte.x > war + 4.0 and mitte.x > ort.x - 26.0:
			_hin(er, mitte.x + 10.0, mitte.y + 14.0)
			return
	_hin(er, ort.x, 270.0)


func _hin(er: Hauptperson, x: float, y: float) -> void:
	var ort := er.global_position
	var richtung := 0 if absf(x - ort.x) < 4.0 else int(signf(x - ort.x))
	if er.zustand == Hauptperson.SCHWIMMT:
		# Auf dem Grund kommt er nicht unter etwas durch, und unter der Decke nicht darüber. Dann hilft ein Stück hoch oder runter.
		_steht = _steht + 1 if richtung != 0 and absf(er.velocity.x) < 6.0 else 0
		var tiefer := y != INF and ort.y < y - 1.0
		var hoeher := y != INF and ort.y > y + 3.0
		# Hält ihn eine Traufe auf, taucht er ein Stück unter ihr durch.
		if y == INF and _steht > 50:
			_unten_durch = 70
		_unten_durch -= 1
		_bot._drueck(richtung, false, tiefer or _unten_durch > 0, _unten_durch <= 0 and (hoeher or y == INF and ort.y > 230.0))
		return
	if er.zustand != Hauptperson.FREI:
		_bot._drueck(0, false, false, er.zustand in [Hauptperson.HAENGT, Hauptperson.KLETTERT])
		return
	var davor := richtung != 0 and (_bot._belegt(er, -5.0, 15.0 * richtung) or _bot._belegt(er, -14.0, 15.0 * richtung) or _bot._belegt(er, -26.0, 15.0 * richtung))
	if er.is_on_floor() and davor and _bot._sprung_rest <= -8:
		_bot._sprung_rest = 26
	_bot._sprung_rest -= 1
	_bot._drueck(richtung, _bot._sprung_rest > 0)
