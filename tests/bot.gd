class_name Bot
extends Node
## Spielt mit simulierten Eingaben: läuft nach rechts, springt, duckt sich, zieht sich hoch, antwortet.
## In der Stadt schaut er sich erst links und dann rechts alles an und geht zuletzt die Treppe hoch. Am zweiten
## Abend steht er von der Bank auf und geht über die Terrasse weiter. Im Neubau holt er die Steine für den Aufzug.
## Im offenen Land wartet er auf ein Pferd, duckt sich in den Böen und setzt sich an den See.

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
		"auswahl_runter": "a1+", "bestaetigen": "b0", "hochziehen_geduckt": "b2",
	},
}

## "erste", "letzte", "schweigen" oder "zufall"
var antwortart := "zufall"
## Leer löst die Aktionen direkt aus. Sonst schickt der Bot echte Tasten oder Gamepad-Ereignisse, siehe GERAETE.
var geraet := ""
var aktiv := true
## Schleicht er am Verrückten vorbei, oder geht er einfach weiter?
var leise := false
## Macht er den Käfig auf?
var neugierig := true
## Wie er durchs Verfallsviertel geht: "dach", "graben" oder "stein".
## In den Häusern mit dem Jäger ist das der Weg ganz oben, ganz unten oder in der Mitte.
var weg := "dach"
## So lange wartet er schon darauf, dass die Luft rein ist.
var _lauert := 0
var _gegen := 0
## Er ist an der Kiste vorbei, bevor sie dort steht, wo er sie braucht.
var _hinter_der_last := false

var _takt := 0
var _sprung_rest := 0
var _denkpause := 0
var _ziel_zeile := -1
## Läuft in der Stadt ohne Plan herum wie jemand, der sich umschaut.
var bummelt := false
## Die Katze läuft als zweiter Spieler mit und macht, was ihr einfällt.
var zu_zweit := false
var _katze_noch := 0

## So lange (in Bildern) hat er bei den Pferden schon gewartet.
var _gewartet := 0

var _abschnitt := 0
var _richtung := 1
var _noch := 0
var _bilder_davor := 0
## Welche Aktionen er gerade drückt.
var _gedrueckt := {}
var _traumspieler := Traumspieler.new()
## Der Weg durch die versunkene Stadt, solange er dort ist.
var _tief: BotVersunken
## Und der über das Gebirge.
var _oben: BotGebirge
## Und der durch das Tal.
var _gruen: BotTal


func _physics_process(delta: float) -> void:
	_takt += 1
	if zu_zweit:
		_katze_spielen()
	var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	if hauptperson == null or not aktiv:
		alles_los()
		return
	var traum := get_tree().get_first_node_in_group("traum") as Node2D
	if traum != null:
		_setze("springen", false)
		_traumspieler.spiele(traum, delta, _setze)
		return
	_traumspieler = Traumspieler.new()
	if bummelt and _bummeln(hauptperson):
		return
	if Dialog.laeuft() and not Dialog.pausiert:
		_laufe(0)
		_setze("hochziehen", false)
		_antworten()
		return
	_setze("bestaetigen", false)
	var gebiet := hauptperson.get_node_or_null("../..") as Gebiet
	if gebiet != null and gebiet.has_node("Figuren/Jaeger"):
		if _in_haeusern(gebiet, hauptperson):
			return
	elif gebiet != null and gebiet.has_node("Figuren/Rudel") and _im_viertel(gebiet, hauptperson):
		return
	if gebiet != null and gebiet.has_node("Welt/Wasserwerk"):
		if _tief == null:
			_tief = BotVersunken.new(self)
		_tief.spiele(gebiet, hauptperson)
		return
	_tief = null
	if gebiet != null and gebiet.has_node("Welt/Kaelte"):
		if _oben == null:
			_oben = BotGebirge.new(self)
		_oben.spiele(gebiet, hauptperson)
		return
	_oben = null
	if gebiet != null and gebiet.has_node("Welt/Klangsteine"):
		if _gruen == null:
			_gruen = BotTal.new(self)
		_gruen.spiele(gebiet, hauptperson)
		return
	_gruen = null
	if gebiet != null and gebiet.has_node("AufDemSee"):
		_sumpf(gebiet, hauptperson)
		return
	if _strecke(hauptperson):
		return
	if neugierig and _im_forst(gebiet, hauptperson):
		return
	if gebiet != null and gebiet.has_node("Welt/Aufzug"):
		_neubau(gebiet, hauptperson)
		return
	if gebiet != null and gebiet.has_node("Welt/Sitzstein"):
		_land(gebiet, hauptperson)
		return
	if gebiet != null and gebiet.einstieg in ["wieder", "terrasse"]:
		var fuss := (gebiet.get_node("Welt/Treppe") as Treppe).global_position.x - hauptperson.global_position.x
		_setze("springen", false)
		_setze("ducken", false)
		if hauptperson.zustand == Hauptperson.FREI and hauptperson.global_position.y > 199.0:
			# Er ist heruntergelaufen und muss die Treppe wieder hinauf.
			_laufe(1 if fuss > -4.0 else -1)
			_setze("hochziehen", absf(fuss) < 12.0)
			return
		_laufe(1 if hauptperson.zustand == Hauptperson.FREI or _takt % 40 < 5 else 0)
		_setze("hochziehen", false)
		return
	if gebiet != null and gebiet.frei:
		_stadt(gebiet, hauptperson)
		return
	_abschnitt = 0
	_setze("links", false)
	_setze("rechts", true)
	_setze("hochziehen", hauptperson.zustand == Hauptperson.HAENGT or hauptperson.zustand == Hauptperson.GEFUEHRT)
	if hauptperson.zustand != Hauptperson.FREI:
		_setze("ducken", false)
		return
	var tief_belegt := _belegt(hauptperson, -5.0, 15.0)
	var mitte_belegt := _belegt(hauptperson, -10.0, 15.0)
	var hoch_belegt := _belegt(hauptperson, -24.0, 15.0) or _belegt_ueber(hauptperson)
	_setze("ducken", (hoch_belegt or _schleicht(hauptperson)) and not mitte_belegt)
	if hauptperson.is_on_floor() and (tief_belegt or mitte_belegt) and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_setze("springen", _sprung_rest > 0)


## Leitern, Kabel, Dampf, der Bus und die Last am Kran. Wahr, solange er damit beschäftigt ist.
func _strecke(hauptperson: Hauptperson) -> bool:
	var ort := hauptperson.global_position
	if hauptperson.zustand == Hauptperson.KLETTERT:
		_drueck(0, false, false, true)
		return true
	if hauptperson.zustand == Hauptperson.VERSTECKT:
		_drueck(1 if _takt % 30 < 3 else 0)
		return true
	if hauptperson.zustand != Hauptperson.FREI:
		return false
	if _last_holen(hauptperson):
		return true
	var schleife := hauptperson.get_node_or_null("../../Welt/Schleife") as Schleife
	if schleife != null and neugierig and schleife.offen_seit < 0 and absf(ort.x - schleife.global_position.x - schleife.kaefig.x - 11.0) < 9.0:
		_drueck(0, false, false, _takt % 30 < 3)
		return true
	for n in get_tree().get_nodes_in_group("leiter"):
		var l := n as Leiter
		var weg := l.global_position.x - ort.x
		if ort.y > l.oben() + 12.0 and ort.y < l.global_position.y + 45.0 and absf(weg) < 26.0:
			var da := absf(weg) < 5.0
			var zu_hoch := ort.y > l.global_position.y + 8.0
			_drueck(0 if da else int(signf(weg)), da and zu_hoch and _takt % 40 < 20, false, da)
			return true
	for n in get_tree().get_nodes_in_group("takt"):
		var t := n as Takt
		var wo := t.von_bis()
		if t.tot or absf(ort.y - t.global_position.y) > 70.0:
			continue
		if t.art == 1 and ort.x > wo.x - 16.0 and ort.x < wo.y + 12.0:
			_drueck(1, false, true)
			return true
		if t.art == 0 and ort.x > wo.x - 24.0 and ort.x < wo.x - 6.0 and (t.gefaehrlich() or t.bis_dahin() < 2.9):
			_drueck(0)
			return true
	for n in get_tree().get_nodes_in_group("tuer"):
		var t := n as Tuer
		var weg := t.global_position.x - ort.x
		if not t.auf and weg > 0.0 and weg < 20.0:
			# Erst rennt er dagegen, dann lässt er sie in Ruhe.
			_gegen += 1
			_drueck(1 if _gegen < 60 else 0)
			return true
	for n in get_tree().get_nodes_in_group("rollt"):
		var b := n as Rollt
		var weg := ort - b.global_position
		if b.unterwegs and not b.angekommen and absf(weg.x) < 83.0 and weg.y < -50.0:
			_drueck(0)
			return true
	for n in get_tree().get_nodes_in_group("pendel"):
		var p := n as Pendel
		var wo := p.von_bis()
		var hoch := p.mitte().y
		if ort.x < wo.x - 34.0 or ort.x > wo.y + 2.0:
			continue
		if p.durchlaessig and ort.y > hoch + 14.0:
			_drueck(1)
			return true
		if ort.y > hoch + 30.0:
			_drueck(-1 if ort.x > wo.x else 1)
			return true
		if ort.x < wo.x - 3.0:
			_drueck(1 if p.mitte().x - 26.0 < wo.x + 5.0 else 0)
			return true
		if p.mitte().x + 26.0 > wo.y - 6.0:
			_drueck(1)
		else:
			var zur_mitte := p.mitte().x + 6.0 - ort.x
			_drueck(0 if absf(zur_mitte) < 4.0 else int(signf(zur_mitte)))
		return true
	return false


## Steht die Kiste noch nicht richtig, geht er über sie zurück und schiebt weiter.
func _last_holen(hauptperson: Hauptperson) -> bool:
	for name: String in ["Kellerkiste", "Wagen"]:
		var last := hauptperson.get_node_or_null("../../Welt/" + name) as Schiebbar
		if last == null or not last.frei(1.0) or absf(hauptperson.global_position.y - last.global_position.y) > 72.0:
			continue
		var halb := last.form.size.x / 2.0
		var weg := hauptperson.global_position.x - last.global_position.x
		if weg < -halb - 14.0:
			_hinter_der_last = false
		elif weg > -halb - 2.0 and hauptperson.global_position.x < last.bis + halb + 8.0:
			_hinter_der_last = true
		if _hinter_der_last:
			_drueck(-1, _takt % 50 < 26)
			return true
	return false


## Sammelt, was am Weg wächst, macht das Feuer an, kocht und isst. Danach geht er weiter.
func _im_forst(gebiet: Gebiet, hauptperson: Hauptperson) -> bool:
	var ort := hauptperson.global_position
	for n in get_tree().get_nodes_in_group("sammelbar"):
		var s := n as Sammelbar
		if not s.genommen and absf(s.global_position.x - ort.x) < 9.0 and absf(s.global_position.y - ort.y) < 12.0:
			_drueck(0, false, false, _takt % 20 < 3)
			return true
	var k := gebiet.get_node_or_null("Welt/Kochstelle") as Kochstelle
	if k == null or absf(k.global_position.x - ort.x) > 40.0:
		return false
	if k.gegessen > 0:
		if k.sitzt():
			_drueck(1 if _takt % 20 < 10 else 0)
		return k.sitzt()
	if k.drin > 0 and not k.fertig():
		_drueck(0)
	else:
		_drueck(0, false, false, _takt % 50 < 3)
	return true


## Drei Wege durchs Verfallsviertel.
func _im_viertel(gebiet: Gebiet, hauptperson: Hauptperson) -> bool:
	var ort := hauptperson.global_position
	var rudel: Rudel = gebiet.get_node("Figuren/Rudel")
	if (gebiet.get_node("Tageslauf") as Tageslauf).schlaeft:
		_drueck(0)
		return true
	if ort.x > 3560.0 or (weg != "dach" and ort.x > 3300.0):
		return false
	if hauptperson.zustand == Hauptperson.VERSTECKT:
		_lauert += 1
		var weiter := _lauert > 90 and (_naechster(rudel, ort.x) > 130.0 or _lauert > 1500)
		_drueck(1 if weiter and _takt % 30 < 3 else 0)
		return true
	if ort.x < 1330.0 and not (weg == "stein" and ort.x > 1100.0):
		return false
	match weg:
		"dach":
			return _ueber_die_daecher(hauptperson, rudel)
		"graben":
			return _durch_den_graben(hauptperson, rudel)
		"stein":
			return _mit_steinen(hauptperson, rudel)
	return false


## Die Wege durch die beiden großen Häuser: wohin, und was er dort macht.
const HAEUSER := {
	"dach": [[2630, 200, "hoch"], [2798, 138, "hoch"], [3464, 76, "sprung"], [3746, 76, "runter"]],
	"stein": [[2630, 200, "hoch"], [2914, 138, "sprung"], [3662, 138, "runter"]],
	"graben": [],
}
var _punkt := 0
var _haeusertag := -1


## Schleicht an dem vorbei, was dort jagt. Kommt es näher, tritt er in eine Tür oder bleibt still stehen.
func _in_haeusern(gebiet: Gebiet, hauptperson: Hauptperson) -> bool:
	var ort := hauptperson.global_position
	if ort.x < 2080.0 or ort.x > 3790.0:
		return false
	var jaeger: Jaeger = gebiet.get_node("Figuren/Jaeger")
	if (gebiet.get_node("Tageslauf") as Tageslauf).schlaeft:
		_drueck(0)
		return true
	if Spielstand.tag != _haeusertag:
		_haeusertag = Spielstand.tag
		_punkt = 0
	var plan: Array = HAEUSER[weg]
	var ziel: Array = plan[_punkt] if _punkt < plan.size() else [4000, 200, "geh"]
	if hauptperson.zustand == Hauptperson.KLETTERT:
		_drueck(0, false, ziel[2] == "runter", ziel[2] != "runter")
		return true
	var hier := absf(jaeger.global_position.y - ort.y) < 30.0
	var weit := absf(jaeger.global_position.x - ort.x) if hier else INF
	if hauptperson.zustand == Hauptperson.VERSTECKT:
		_lauert += 1
		_drueck(1 if weit > 170.0 and _lauert > 60 and _takt % 30 < 3 else 0)
		return true
	_lauert = 0
	if hauptperson.zustand != Hauptperson.FREI:
		_drueck(1, false, false, hauptperson.zustand == Hauptperson.HAENGT)
		return true
	if weit < 150.0 and ort.x > 2660.0:
		for n in get_tree().get_nodes_in_group("versteck"):
			var v := n as Versteck
			var hin := v.global_position.x - ort.x
			if v.deckung == 0 and absf(hin) < 60.0 and absf(v.global_position.y - ort.y) < 12.0:
				var da := absf(hin) < 6.0
				_drueck(0 if da else int(signf(hin)), false, not da, da and _takt % 20 < 3)
				return true
		if weit < 90.0 and _takt % 900 < 600:
			_drueck(0, false, true)
			return true
	# Ist er auf einem anderen Stockwerk als geplant, geht er unten hinaus.
	if absf(ort.y - ziel[1]) > 14.0 and hauptperson.is_on_floor() and ziel[2] != "geh":
		if ort.x > ziel[0] + 12.0:
			_punkt = plan.size()
			return true
	var dorthin: float = ziel[0] - ort.x
	match ziel[2]:
		"hoch", "runter":
			var oben: float = {2630: 138.0, 2798: 76.0}.get(ziel[0], 200.0)
			if absf(ort.y - oben) < 4.0 and absf(dorthin) < 40.0:
				_punkt += 1
				return true
			if absf(dorthin) < 5.0:
				_drueck(0, false, ziel[2] == "runter" and _takt % 12 < 6, ziel[2] == "hoch")
				return true
		"sprung":
			if dorthin < 4.0:
				_punkt += 1
				_sprung_rest = 26
	var leise_weiter := ort.x > 2650.0 and jaeger.global_position.distance_to(ort) < 300.0 and _sprung_rest <= 0
	if ort.y > 180.0 and ort.x > 3500.0 and ort.x < 3640.0:
		_drueck(1, false, true)
		return true
	if ort.x < 2660.0:
		_oben_weiter(hauptperson)
		if dorthin < 40.0 and ziel[2] == "hoch":
			_drueck(int(signf(dorthin)))
		return true
	_sprung_rest -= 1
	_drueck(int(signf(dorthin)), _sprung_rest > 0, leise_weiter)
	return true


func _naechster(rudel: Rudel, x: float) -> float:
	var weit := INF
	for h: Rudelhund in rudel.hunde():
		if h.tun != 11 and not h.satt():
			weit = minf(weit, absf(h.global_position.x - x))
	return weit


## Läuft, springt über Lücken und auf alles hinauf.
func _oben_weiter(hauptperson: Hauptperson) -> void:
	var von := hauptperson.global_position + Vector2(11, -4)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(0, 40), 1, [hauptperson.get_rid()])
	var luecke := hauptperson.get_world_2d().direct_space_state.intersect_ray(frage).is_empty()
	var davor := _belegt(hauptperson, -5.0, 15.0) or _belegt(hauptperson, -12.0, 15.0) or _belegt(hauptperson, -21.0, 15.0)
	if hauptperson.is_on_floor() and (davor or luecke) and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_drueck(1, _sprung_rest > 0)


func _ueber_die_daecher(hauptperson: Hauptperson, rudel: Rudel) -> bool:
	var ort := hauptperson.global_position
	if hauptperson.zustand != Hauptperson.FREI:
		return hauptperson.zustand == Hauptperson.KLETTERT and _strecke(hauptperson)
	# Wo es hinuntergeht, schaut er erst, ob einer in der Nähe ist.
	for kante: float in [1560.0, 2546.0]:
		if ort.y < 170.0 and absf(ort.x - kante) < 14.0 and _lauert < 1500:
			_lauert += 1
			if _lauert < 60 or _naechster(rudel, kante + 90.0) < 210.0:
				_drueck(0)
				return true
			_lauert = 1500
	if absf(ort.x - 1800.0) < 40.0 or ort.x > 2700.0:
		_lauert = 0
	if ort.y > 170.0 and ort.x > 1704.0 and ort.x < 1740.0:
		return _strecke(hauptperson)
	_oben_weiter(hauptperson)
	return true


## Geduckt unter den Brettern hindurch, in den Lücken von Versteck zu Versteck.
func _durch_den_graben(hauptperson: Hauptperson, rudel: Rudel) -> bool:
	var ort := hauptperson.global_position
	if hauptperson.zustand != Hauptperson.FREI:
		_drueck(1, false, false, hauptperson.zustand == Hauptperson.HAENGT)
		return true
	var unten := ort.y > 210.0
	var bemerkt := 0.0
	for h: Rudelhund in rudel.hunde():
		if absf(h.global_position.x - ort.x) < 230.0:
			bemerkt = maxf(bemerkt, h.gewahr)
	if not unten and (bemerkt > 0.35 or _lauert > 0):
		for n in get_tree().get_nodes_in_group("versteck"):
			var v := n as Versteck
			var hin := v.global_position.x - ort.x
			var zurueck := false
			for h: Rudelhund in rudel.hunde():
				zurueck = zurueck or absf(h.global_position.x - ort.x) < 230.0 and not v.deckt(Vector2(v.global_position.x - 10.0, ort.y), h.global_position.x)
			if v.deckung != 0 and zurueck:
				continue
			if absf(hin) > 70.0 or absf(v.global_position.y - ort.y) > 12.0:
				continue
			var da := absf(hin) < 6.0
			if v.deckung == 0:
				_drueck(0 if da else int(signf(hin)), false, false, da and _takt % 20 < 3)
				_lauert = 0
				return true
			_lauert += 1
			if _lauert > 1200 or (bemerkt < 0.1 and _naechster(rudel, ort.x) > 120.0):
				_lauert = -200
				break
			_drueck(0 if da else int(signf(hin)), false, da)
			return true
	_lauert = mini(_lauert + 1, 0) if _lauert < 0 else 0
	if unten:
		# Steht einer am Ausstieg, geht er ein Stück zurück und wartet.
		for h: Rudelhund in rudel.hunde():
			var hin := h.global_position.x - ort.x
			var ausstieg := 2175.0 if ort.x < 2200.0 else 2867.0
			if absf(h.global_position.x - ausstieg) < 40.0 and ausstieg - ort.x < 110.0 and h.gewahr > 0.1 and h.tun != 11 and _takt % 1500 > 300:
				_drueck(-1 if hin < 70.0 else 0, false, true)
				return true
	var davor := _belegt(hauptperson, -5.0, 15.0) or _belegt(hauptperson, -10.0, 15.0)
	davor = davor or (not unten and _belegt(hauptperson, -21.0, 15.0))
	var decke := _belegt_ueber(hauptperson) or _belegt(hauptperson, -24.0, 15.0)
	if hauptperson.is_on_floor() and davor and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_drueck(1, _sprung_rest > 0, (unten or bemerkt > 0.05) and not davor or (decke and not davor))
	return true


## Geht unten durch und wirft, sobald ihn einer anknurrt.
func _mit_steinen(hauptperson: Hauptperson, rudel: Rudel) -> bool:
	var ort := hauptperson.global_position
	if hauptperson.zustand != Hauptperson.FREI:
		_drueck(1, false, false, hauptperson.zustand == Hauptperson.HAENGT)
		return true
	var naechster: Rudelhund = null
	for h: Rudelhund in rudel.hunde():
		if h.tun in [7, 8, 10] and absf(h.global_position.x - ort.x) < 190.0:
			if naechster == null or absf(h.global_position.x - ort.x) < absf(naechster.global_position.x - ort.x):
				naechster = h
	if hauptperson.haende_voll:
		if naechster != null:
			var hin := signf(naechster.global_position.x - ort.x)
			var blickt := hauptperson.blick == hin
			_drueck(0 if blickt else int(hin), false, false, blickt and _takt % 24 < 3)
			return true
	else:
		for n in get_tree().get_nodes_in_group("wurfding"):
			var w := n as Wurfding
			var hin := w.global_position.x - ort.x
			if ort.y < 210.0 and String(w.name).begins_with("Stein") and w.liegt() and absf(hin) < 60.0 and absf(w.global_position.y - ort.y) < 14.0:
				var da := absf(hin) < 8.0
				_drueck(0 if da else int(signf(hin)), false, false, da and _takt % 20 < 3)
				return true
	if ort.x < 1330.0:
		return false
	_oben_weiter(hauptperson)
	return true


func _schleicht(hauptperson: Hauptperson) -> bool:
	if not leise:
		return false
	for n in get_tree().get_nodes_in_group("verrueckter"):
		var weg := (n as Node2D).global_position.x - hauptperson.global_position.x
		if weg < 215.0 and weg > -90.0:
			return true
	return false


func _drueck(richtung: int, springen := false, ducken := false, hochziehen := false) -> void:
	_laufe(richtung)
	_setze("springen", springen)
	_setze("ducken", ducken)
	_setze("hochziehen", hochziehen)


## Erst nach links bis ans Wasser, dann nach rechts bis hinter die Fundstücke, dann die Treppe hoch zur Bank.
func _stadt(gebiet: Gebiet, hauptperson: Hauptperson) -> void:
	var x := hauptperson.global_position.x
	if gebiet.einstieg == "daheim" and _abschnitt < 10:
		_abschnitt = 10
	elif gebiet.einstieg != "daheim" and _abschnitt >= 10:
		_abschnitt = 0
	var treppe := gebiet.get_node("Welt/Treppe") as Treppe
	var bank := gebiet.get_node("Welt/BankOben") as Node2D
	var vor := _etwas_vor_ihm(hauptperson)
	if vor != null:
		_davor(vor)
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
			_abschnitt = 2 if Spielstand.abende > 0 or treppe.offen else 3
	elif _abschnitt == 3 or _abschnitt == 4:
		# Der erste Abend: nach Hause, zur Tür und ins Bett.
		var zimmer := gebiet.get_node("Welt/Daheim/Zimmer") as Wohnung
		var ziel := 1951.0 if _abschnitt == 3 else 2016.0
		var da := absf(ziel - x) < 6.0
		_laufe(0 if da else (1 if ziel > x else -1))
		_setze("hochziehen", da and _takt % 40 < 2)
		if _abschnitt == 3 and zimmer.ganz_offen():
			_abschnitt = 4
		elif _abschnitt == 4 and not zimmer.drin:
			_abschnitt = 3
	elif _abschnitt == 10:
		# Am nächsten Abend erst zur Nachbarin, dann wartet er, bis der alte Mann oben war.
		_laufe(-1)
		_setze("hochziehen", false)
		if x < 1770.0:
			_abschnitt = 11
	elif treppe.drauf:
		var da := hauptperson.global_position.distance_to(bank.global_position) < 12.0
		_laufe(0 if da else 1)
		_setze("hochziehen", da and _takt % 20 < 2)
	else:
		var weg := treppe.global_position.x - x
		_laufe(0 if absf(weg) < 8.0 and not treppe.offen else (1 if weg > -4.0 else -1))
		_setze("hochziehen", treppe.offen and absf(weg) < 12.0)


## Schaut sich alles an, legt Steine in den Korb, bis es reicht, und fährt hoch.
func _neubau(gebiet: Gebiet, hauptperson: Hauptperson) -> void:
	_setze("springen", false)
	_setze("ducken", false)
	_setze("hochziehen", hauptperson.zustand == Hauptperson.HAENGT)
	if hauptperson.zustand != Hauptperson.FREI:
		return
	var vor := _etwas_vor_ihm(hauptperson)
	if vor != null and gebiet.verlassen == false:
		_davor(vor)
		return
	_bilder_davor = 0
	var aufzug := gebiet.get_node("Welt/Aufzug") as Aufzug
	var x := hauptperson.global_position.x
	var korb := aufzug.global_position.x - 48.0
	var ziel := INF
	# Steht er unten und sie ist oben, holt er sie.
	if aufzug.stand > 0.0 and hauptperson.global_position.y > 180.0 and x > aufzug.global_position.x - 50.0 and x < aufzug.global_position.x + 32.0:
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
			tiefer = stein.y > 180.0 and stein.x > aufzug.global_position.x - 62.0 and hauptperson.global_position.y < 160.0
			if tiefer:
				ziel = maxf(ziel, aufzug.global_position.x - 40.0)
		elif aufzug.stand < aufzug.hoehe:
			ziel = aufzug.global_position.x
	if ziel == INF:
		_laufe(1)
		return
	var weg := ziel - x
	# Mit einem Stein muss er erst aus dem Schacht heraus, von unten reicht er nicht an den Korb.
	var im_schacht := aufzug.traegt_stein() and hauptperson.global_position.y > 190.0 and x > aufzug.global_position.x - 50.0
	var da := absf(weg) < 6.0 and not tiefer and not im_schacht
	# Auf der Bühne wartet er, bis sie steht.
	if aufzug.stand > 0.0 and aufzug.auf_der_buehne():
		_laufe(0)
		return
	_laufe(-1 if im_schacht else (0 if da else (1 if weg > 0.0 else -1)))
	# Aus dem Schacht kommt er nur mit einem Sprung an die Kante.
	_setze("springen", (im_schacht or weg < 0.0) and x > aufzug.global_position.x - 50.0 and hauptperson.global_position.y > 190.0 and _takt % 40 < 20)
	_setze("hochziehen", da and _takt % 30 < 2)


## Bleibt bei den Pferden stehen, bis eins kommt. In einer Böe geht er geduckt weiter. Am See setzt er sich.
func _land(gebiet: Gebiet, hauptperson: Hauptperson) -> void:
	_setze("springen", false)
	_setze("ducken", false)
	_setze("hochziehen", hauptperson.zustand == Hauptperson.HAENGT)
	if hauptperson.zustand != Hauptperson.FREI:
		var hell := (gebiet.get_node("Ablauf") as Land).tageszeit() > 1.77
		_laufe(1 if hell and _takt % 60 < 5 else 0)
		return
	var x := hauptperson.global_position.x
	if x > 1230.0 and x < 1300.0 and _gewartet < 1200:
		var vertraut := get_tree().get_nodes_in_group("pferd").any(func(p: Pferd) -> bool: return p.vertraut)
		if not vertraut:
			_gewartet += 1
			_laufe(0)
			return
	var stein := (gebiet.get_node("Welt/Sitzstein") as Node2D).global_position.x - x
	if stein < 60.0 and (gebiet.get_node("Ablauf") as Land).tageszeit() < 1.77:
		_laufe(0 if absf(stein) < 8.0 else (1 if stein > 0.0 else -1))
		_setze("hochziehen", absf(stein) < 8.0 and _takt % 30 < 3)
		return
	# Rennt er auf sie zu, laufen sie weg. Also lässt er die Taste immer wieder kurz los.
	_laufe(0 if x > 900.0 and x < 1300.0 and _takt % 25 < 2 else 1)
	_setze("ducken", hauptperson.gegenwind > 0.2)
	if hauptperson.is_on_floor() and (_belegt(hauptperson, -5.0, 15.0) or _belegt(hauptperson, -10.0, 15.0)) and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	if hauptperson.gegenwind < 0.2:
		_setze("springen", _sprung_rest > 0)


## Durch den Sumpf: Solange eins der Tiere unruhig ist, steht er still. Über das tiefe Wasser lässt er sich tragen.
func _sumpf(gebiet: Gebiet, er: Hauptperson) -> void:
	var ort := er.global_position
	_setze("ducken", false)
	var rohre := gebiet.get_node("Welt/Rohre") as Rohrspiel
	if rohre.ist_dabei():
		_blasen(rohre)
		return
	if er.zustand == Hauptperson.KLETTERT:
		_drueck(0, false, false, true)
		return
	if er.zustand == Hauptperson.SCHWIMMT:
		_drueck(1)
		return
	if er.zustand != Hauptperson.FREI:
		_drueck(0, false, false, er.zustand == Hauptperson.HAENGT)
		return
	var etwas := _etwas_vor_ihm(er)
	if etwas != null and neugierig:
		_davor(etwas)
		return
	if _auf_dem_floss(gebiet, er) or _mit_der_planke(gebiet, er):
		return
	if neugierig and (_an_den_rohren(gebiet, er) or _bei_den_wuermchen(gebiet, er)):
		return
	var alt := gebiet.get_node("Figuren/Alter") as Brocken
	if alt.auf_dem_ruecken():
		var drueben := alt.global_position.x > alt.wo.y - 8.0
		_drueck(1 if drueben else 0, false)
		return
	var weg := alt.global_position.x - 4.0 - ort.x
	if weg > 0.0 and weg < 68.0 and er.is_on_floor():
		_drueck(1, _takt % 40 < 20)
		return
	var auf := gebiet.get_node("Welt/Aufstieg") as Leiter
	weg = auf.global_position.x - ort.x
	if ort.y > auf.oben() + 12.0 and absf(weg) < 26.0:
		_drueck(0 if absf(weg) < 4.0 else int(signf(weg)), false, false, absf(weg) < 4.0)
		return
	for b: Brocken in get_tree().get_nodes_in_group("brocken"):
		var abstand := absf(b.global_position.x - ort.x)
		if b.traegt or abstand > 270.0 or not er.is_on_floor():
			continue
		var wach := b.was_es_tut() not in ["Liegt", "Schaut", "LegtSich"]
		_lauert = 1 if wach or b.wie_unruhig() > (0.12 if _lauert > 0 else 0.62) else 0
		if _lauert > 0 and _nass(er):
			_drueck(0)
			return
	_laufe(1)
	_setze("hochziehen", false)
	var davor := _belegt(er, -5.0, 15.0) or _belegt(er, -10.0, 15.0) or _belegt(er, -24.0, 15.0)
	if er.is_on_floor() and davor and _sprung_rest <= -8:
		_sprung_rest = 26
	_sprung_rest -= 1
	_setze("springen", _sprung_rest > 0)


## Er stößt sich ab, solange kein Tier unruhig ist. Wo ein Stamm quer hängt, duckt er sich und lässt sich treiben.
func _auf_dem_floss(gebiet: Gebiet, er: Hauptperson) -> bool:
	var floss := gebiet.get_node("Welt/Floss1") as Floss
	if not floss.drauf() or floss.global_position.x > floss.wo.y - 3.0:
		return false
	var ort := er.global_position
	for i in 3:
		var weg := (gebiet.get_node("Welt/Quer%d" % (i + 1)) as Node2D).global_position.x - ort.x
		if weg > -92.0 and weg < 104.0:
			_drueck(0, false, true, floss.tempo < 14.0 and _takt % 8 < 4)
			return true
	if ort.x - floss.global_position.x > 12.0:
		_drueck(-1)
		return true
	if er.blick < 0.0:
		_drueck(1 if _takt % 6 < 3 else 0)
		return true
	var ruhig := true
	for b: Brocken in get_tree().get_nodes_in_group("brocken"):
		var wach := b.was_es_tut() not in ["Liegt", "Schaut", "LegtSich"]
		if absf(b.global_position.x - ort.x) < 260.0 and (wach or b.wie_unruhig() > 0.5):
			ruhig = false
	_drueck(0, false, false, ruhig and floss.tempo < 40.0 and _takt % 8 < 4)
	return true


## Über jede Lücke legt er die Planke, und von drüben holt er sie nach.
func _mit_der_planke(gebiet: Gebiet, er: Hauptperson) -> bool:
	var planke := gebiet.get_node("Welt/Planke1") as Planke
	var ort := er.global_position
	var lueckenrand := 0.0
	for l: Luecke in get_tree().get_nodes_in_group("luecke"):
		var rand := l.global_position.x - l.breite / 2.0
		if rand > ort.x - 4.0 and rand < ort.x + 200.0 and absf(l.global_position.x - planke.global_position.x) > 4.0:
			lueckenrand = rand
	if lueckenrand == 0.0 or ort.y > 190.0:
		return false
	if planke.getragen:
		var da := lueckenrand - ort.x < 12.0
		_drueck(0 if da else 1, false, false, da and _takt % 30 < 3)
		return true
	var weg := planke.global_position.x + 66.0 - ort.x
	if absf(weg) > 190.0:
		return false
	var dran := absf(weg) < 5.0
	_drueck(0 if dran else int(signf(weg)), false, false, dran and _takt % 30 < 3)
	return true


## Er bläst den Fröschen nach, was sie rufen, bis alle vier Runden geschafft sind.
func _an_den_rohren(gebiet: Gebiet, er: Hauptperson) -> bool:
	var rohre := gebiet.get_node("Welt/Rohre") as Rohrspiel
	var weg := rohre.global_position - er.global_position
	if rohre.runde >= 4 or absf(weg.y) > 14.0 or absf(weg.x) > 60.0 or weg.x < -30.0:
		return false
	var dran := absf(weg.x) < 30.0
	_drueck(0 if dran else 1, false, false, dran and _takt % 30 < 3)
	return true


func _blasen(rohre: Rohrspiel) -> void:
	if rohre.runde >= 4:
		_gewartet += 1
		_drueck(0, false, _gewartet > 500 and _takt % 30 < 3)
		return
	_gewartet = 0
	var hin := signi(rohre.dran() - rohre.wahl) if rohre.dran() >= 0 else 0
	var jetzt := _takt % 24 < 3
	_drueck(hin if jetzt else 0, false, false, rohre.dran() >= 0 and hin == 0 and jetzt)


## Im Dunkeln wartet er, bis alle zusammen blinken und weiterziehen.
func _bei_den_wuermchen(gebiet: Gebiet, er: Hauptperson) -> bool:
	var tiere := gebiet.get_node("Welt/Wuermchen") as Gluehwuermchen
	if tiere.platz + 1 >= tiere.plaetze.size() or absf(tiere.plaetze[tiere.platz].x - er.global_position.x) > 30.0:
		_gewartet = 0
		return false
	_gewartet += 1
	_drueck(0)
	return _gewartet < 1500


func _nass(er: Hauptperson) -> bool:
	for w: Wasser in get_tree().get_nodes_in_group("wasser"):
		if Rect2(w.global_position, w.groesse).has_point(er.global_position + Vector2(0, -1)):
			return true
	return false


## Dreht um, bleibt stehen, springt, duckt sich, greift nach allem und läuft auch aus Gesprächen weg.
func _bummeln(hauptperson: Hauptperson) -> bool:
	var gebiet := hauptperson.get_node_or_null("../..") as Gebiet
	if gebiet == null or hauptperson.zustand not in [Hauptperson.FREI, Hauptperson.KLETTERT, Hauptperson.VERSTECKT]:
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
func _etwas_vor_ihm(hauptperson: Hauptperson) -> Kleinigkeit:
	if _bilder_davor > 400 or hauptperson.zustand != Hauptperson.FREI:
		return null
	for n in get_tree().get_nodes_in_group("entdeckung"):
		var k := n as Kleinigkeit
		if k == null or k.entdeckt or k.anlass == 0:
			continue
		var weg := k.abstand()
		var nah := minf(k.weite - 5.0, 10.0) + (18.0 if _bilder_davor > 0 else 0.0)
		if absf(weg.x) < nah and absf(weg.y) < 20.0:
			return k
	return null


## Ist er im Rennen daran vorbeigerutscht, geht er ein Stück zurück.
func _davor(k: Kleinigkeit) -> void:
	_bilder_davor += 1
	var weg := k.abstand().x
	var da := absf(weg) < minf(k.weite - 3.0, 10.0)
	_laufe(0 if da else int(signf(weg)))
	_setze("hochziehen", da and k.anlass == 2 and _takt % 30 < 2)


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


func _belegt(hauptperson: Hauptperson, hoehe: float, weite: float) -> bool:
	var von := hauptperson.global_position + Vector2(0, hoehe)
	var frage := PhysicsRayQueryParameters2D.create(von, von + Vector2(weite, 0), 1, [hauptperson.get_rid()])
	var treffer := hauptperson.get_world_2d().direct_space_state.intersect_ray(frage)
	if treffer.is_empty():
		return false
	# Was sich noch schieben lässt, wird geschoben und nicht übersprungen.
	var last := treffer["collider"] as Schiebbar
	return (last == null or not last.frei(1.0)) and absf((treffer["normal"] as Vector2).x) > 0.75


func _belegt_ueber(hauptperson: Hauptperson) -> bool:
	if not hauptperson.geduckt:
		return false
	var von := hauptperson.global_position + Vector2(-6, -12)
	for x: float in [0.0, 6.0, 12.0]:
		var frage := PhysicsRayQueryParameters2D.create(von + Vector2(x, 0), von + Vector2(x, -15), 1, [hauptperson.get_rid()])
		if not hauptperson.get_world_2d().direct_space_state.intersect_ray(frage).is_empty():
			return true
	return false


func _setze(aktion: String, an: bool) -> void:
	if not geraet.is_empty():
		# Nach unten und nach oben zugleich geht mit einem Stick nicht. Geduckt nimmt er den Knopf.
		if aktion == "hochziehen" and GERAETE[geraet].has("hochziehen_geduckt"):
			var unten: bool = _gedrueckt.get("ducken", false)
			_setze("hochziehen_geduckt", an and unten)
			an = an and not unten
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


func _katze_spielen() -> void:
	_katze_noch -= 1
	if _katze_noch <= 0:
		_katze_noch = randi_range(20, 110)
		var wohin: int = [-1, 0, 1, 1, 1].pick_random()
		_katze("katze_links", wohin < 0)
		_katze("katze_rechts", wohin > 0)
		_katze("katze_ducken", randf() < 0.12)
	_katze("katze_springen", _katze_noch % 40 < 12 and _katze_noch > 30)
	_katze("katze_machen", _katze_noch == 25)


func _katze(aktion: String, an: bool) -> void:
	if an:
		Input.action_press(aktion)
	else:
		Input.action_release(aktion)


func alles_los() -> void:
	for a: String in ["links", "rechts", "springen", "ducken", "hochziehen", "auswahl_runter", "bestaetigen"]:
		_setze(a, false)
