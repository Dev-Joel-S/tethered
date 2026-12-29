extends Node
## Spielt das Spiel mit dem Bot durch und macht auf Wunsch Bildschirmfotos.
##
## godot --path . res://tests/durchlauf.tscn --fixed-fps 60 -- --start=wald --bis=ende --bilder=/pfad --abstand=2
## Mit --geraet=wasd, pfeile, kreuz oder stick drückt der Bot echte Tasten und Knöpfe.
## Mit --zuzweit=ja läuft die Katze als zweiter Spieler mit.
## Mit --leise=ja schleicht er am Verrückten vorbei.
## Mit --bummeln=ja läuft er planlos herum, --max begrenzt dann die Sekunden.
## Mit --erst=30 spielt er vorher so viele Sekunden normal.
## Mit --spur=2 schreibt er alle zwei Sekunden auf, wo er gerade ist.
## Mit --tief=12 fängt er in der versunkenen Stadt beim zwölften Punkt seines Weges an.
## Mit --bummelzeit=200 hört er nach so vielen Sekunden damit auf und muss trotzdem noch ans Ziel kommen.

const AUF_DER_TREPPE: Array[String] = ["Falter2"]

var _start := "aufbruch"
var _bis := ""
var _bilder := ""
var _abstand := 2.0
var _hoechstens := 1200.0
var _antwort := "zufall"
var _geraet := ""
var _bummelt := false
## Ein zweiter Bot spielt die Katze.
var _zu_zweit := false
var _katze_weit_weg := 0
## Ob er in diesem Gebiet gebummelt hat. Dann darf er etwas übersehen.
var _hier_gebummelt := false
var _bummelzeit := INF
## Bis dahin spielt er erst normal, dann bummelt er.
var _erst := 0.0
var _raum := ""
var _spur := 0.0
var _letzte_spur := 0.0
var _leise := false
## Wie er durchs Verfallsviertel geht, siehe bot.gd
var _weg := "dach"
var _neugierig := true
var _lag := false
var _schlief := false
var _er_da := false
var _auftritte := 0
var _auftritte_neubau := 0
## Hat im offenen Land ein Pferd den Kopf vor ihm gesenkt?
var _vertraut := false
var _stoerungen: Array[String] = []
## Was es in der Stadt zu entdecken gibt und der Bot noch nicht gefunden hat.
var _uebrig: Array[String] = []

var _haupt: Haupt
var _bot: Bot
var _zeit := 0.0
var _von := INF
var _weit := -INF
var _letztes_bild := -99.0
var _nummer := 0
var _letzte_szene := ""


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var teile := a.trim_prefix("--").split("=")
		if teile.size() < 2:
			continue
		match teile[0]:
			"start": _start = teile[1]
			"bis": _bis = teile[1]
			"bilder": _bilder = teile[1]
			"ab": _letztes_bild = float(teile[1]) - _abstand
			"abstand": _abstand = float(teile[1])
			"max": _hoechstens = float(teile[1])
			"antwort": _antwort = teile[1]
			"geraet": _geraet = teile[1]
			"bummeln": _bummelt = teile[1] == "ja"
			"bummelzeit":
				_bummelzeit = float(teile[1])
				_bummelt = true
			"erst": _erst = float(teile[1])
			"raum": _raum = teile[1]
			"spur": _spur = float(teile[1])
			"weg": _weg = teile[1]
			"leise": _leise = teile[1] == "ja"
			"neugierig": _neugierig = teile[1] == "ja"
			"zuzweit": _zu_zweit = teile[1] == "ja"
			"saat": seed(int(teile[1]))
			"bleiben": BotTal.bleiben = teile[1] == "ja"
			"tief": BotVersunken.ab = int(teile[1])
	Spielstand.datei = ""
	_haupt = (load("res://spiel/haupt.tscn") as PackedScene).instantiate()
	if not _start.is_empty():
		_haupt.start = _start
	if _start in ["aufprall", "leere", "forst", "verfall", "haeuser", "stadt", "treppe", "daheim", "titel", "wieder", "neubau", "wohnung", "land", "terrasse", "sumpf", "versunken", "gebirge", "tal"]:
		Spielstand.frei = true
		Spielstand.verletzung = {"forst": 0.95, "verfall": 0.62, "haeuser": 0.45, "stadt": 0.1, "titel": 0.0, "wieder": 0.0, "neubau": 0.0, "land": 0.0, "sumpf": 0.0, "versunken": 0.0, "gebirge": 0.0, "tal": 0.0}.get(_start, 1.0)
	_bot = Bot.new()
	_bot.antwortart = _antwort
	_bot.geraet = _geraet
	_bot.bummelt = _bummelt
	_bot.leise = _leise
	_bot.weg = _weg
	_bot.neugierig = _neugierig
	_bot.zu_zweit = _zu_zweit
	if _zu_zweit:
		Eingabe.katze_an_tastatur()
	if _raum.is_empty():
		add_child(_haupt)
	else:
		# Ein Testraum statt des Spiels
		_haupt.aktueller_name = "raum"
		add_child((load(_raum) as PackedScene).instantiate())
	add_child(_bot)


## Wie oft es den Verrückten gerade gibt, egal ob vorn, am Fenster oder nur als Gestalt.
func _verrueckte() -> int:
	var n := 0
	for er in get_tree().get_nodes_in_group("verrueckter"):
		n += 0 if er.is_queued_for_deletion() else 1
	var gebiet := _haupt.find_child("Welt", true, false)
	if _haupt.aktueller_name != "haeuser" or gebiet == null:
		return n
	for k in gebiet.get_children():
		if (k is ColorRect and k.z_index == -5) or (k is Koerper and k.blattname == "verrueckter"):
			n += 0 if k.is_queued_for_deletion() else 1
	return n


## Bei welchem Punkt seines Weges der Bot ist.
func _punkt() -> String:
	var kitz := get_tree().get_first_node_in_group("kitz") as Kitz
	if kitz != null:
		return "%s Zicklein %s %s" % [_bot._gruen.wo() if _bot._gruen != null else "", kitz.was(), kitz.global_position.round()]
	return _bot._tief.wo() + " " if _bot._tief != null else _bot._oben.wo() + " " if _bot._oben != null else ""


func _fisch() -> String:
	var f := _haupt.find_child("Fisch", true, false) as LangerFisch
	return "" if f == null else "Fisch %s %s nass %.1f" % [f.was_er_tut(), f.wo_ist_er().round(), f.nass]


## Die gespielte Katze darf nie lange irgendwo weit weg festsitzen.
func _katze_pruefen() -> void:
	var er := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	var begleitung := _haupt.find_child("Begleitung", true, false) as Begleitung
	var katze := begleitung.katze() if begleitung != null else null
	if er == null or katze == null or katze.bleibt or katze.global_position.distance_to(er.global_position) < 420.0:
		_katze_weit_weg = 0
		return
	_katze_weit_weg += 1
	if _katze_weit_weg > 1200:
		print("FEHLER: Die Katze hängt in %s bei %s fest, er ist bei %s" % [_letzte_szene, katze.global_position, er.global_position])
		_ende(1)


func _process(delta: float) -> void:
	_zeit += delta
	if _zu_zweit:
		_katze_pruefen()
	if _haupt.aktueller_name != _letzte_szene:
		if _letzte_szene == "haeuser" and _auftritte != 1 and _haupt.aktueller_name == "stadt":
			print("FEHLER: Der Verrückte war nicht genau einmal da")
			_ende(1)
			return
		if _letzte_szene == "stadt" and _haupt.aktueller_name == "titel":
			print("FEHLER: Er war oben, ohne daheim geschlafen zu haben")
			_ende(1)
			return
		if _letzte_szene == "stadt" and _haupt.aktueller_name == "daheim" and _stoerungen != (["fenster", "stillstand", "takt"] as Array[String]):
			print("FEHLER: Störungen unvollständig: ", _stoerungen)
			_ende(1)
			return
		# Am ersten Abend geht er schlafen. Die Treppe kommt erst am zweiten dran.
		if _letzte_szene == "stadt" and _haupt.aktueller_name == "daheim":
			_uebrig.assign(_uebrig.filter(func(name: String) -> bool: return name not in AUF_DER_TREPPE))
		if (_letzte_szene == "stadt" and _haupt.aktueller_name == "daheim" or _letzte_szene == "daheim" and _haupt.aktueller_name == "titel") and not _uebrig.is_empty() and not _hier_gebummelt and not _bummelt:
			print("FEHLER: nicht entdeckt: ", _uebrig)
			_ende(1)
			return
		if _letzte_szene == "neubau" and _haupt.aktueller_name == "land" and not _hier_gebummelt and (_auftritte_neubau != 1 or not _uebrig.is_empty()):
			print("FEHLER: Neubau, Auftritte: %d, nicht entdeckt: %s" % [_auftritte_neubau, _uebrig])
			_ende(1)
			return
		if _letzte_szene == "land" and _haupt.aktueller_name == "sumpf" and not _hier_gebummelt and not (_vertraut and _uebrig.is_empty()):
			print("FEHLER: Land, ein Pferd kam: %s, nicht entdeckt: %s" % [_vertraut, _uebrig])
			_ende(1)
			return
		if _letzte_szene in ["sumpf", "versunken", "gebirge", "tal"] and _haupt.aktueller_name != "bleiben" and not _hier_gebummelt and _bot.neugierig and not _uebrig.is_empty():
			print("FEHLER: %s, nicht entdeckt: %s" % [_letzte_szene, _uebrig])
			_ende(1)
			return
		_auftritte_neubau = 0
		_letzte_szene = _haupt.aktueller_name
		if _letzte_szene in ["stadt", "treppe"]:
			(_haupt.aktuell.get_node("Stoerungen") as Stoerungen).passiert.connect(_bei_stoerung)
		if _letzte_szene in ["stadt", "daheim", "treppe", "neubau", "land", "sumpf", "versunken", "gebirge", "tal"]:
			_uebrig.clear()
			_hier_gebummelt = _bummelt
			for n in get_tree().get_nodes_in_group("entdeckung"):
				var k := n as Kleinigkeit
				if k != null and (_letzte_szene != "daheim" or String(k.name) in AUF_DER_TREPPE):
					_uebrig.append(String(k.name))
					k.bemerkt.connect(_bei_entdeckung.bind(String(k.name)))
		print("[%6.1f s] Szene: %s" % [_zeit, _letzte_szene])
		if _letzte_szene == _bis:
			_ende(0)
			return
	var verrueckte := _verrueckte()
	if verrueckte > 1:
		print("FEHLER: Den Verrückten gibt es %d-mal zugleich" % verrueckte)
		_ende(1)
		return
	var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	if _spur > 0.0 and hauptperson != null and _zeit - _letzte_spur >= _spur:
		_letzte_spur = _zeit
		var jaeger := get_tree().get_first_node_in_group("jaeger") as Jaeger
		print("[%6.1f s] %s Zustand %d Tag %d %s%s" % [_zeit, hauptperson.global_position.round(), hauptperson.zustand, Spielstand.tag, _punkt(),_fisch() if jaeger == null else "Jäger %s tut %d" % [jaeger.global_position.round(), jaeger.tut]])
	if hauptperson != null and (hauptperson.zustand == Hauptperson.GESTOSSEN) != _lag:
		_lag = not _lag
		if _lag:
			print("[%6.1f s] Hauptperson umgestoßen bei x=%.0f" % [_zeit, hauptperson.global_position.x])
	var lauf := _haupt.aktuell.get_node_or_null("Tageslauf") as Tageslauf if _haupt.aktuell != null else null
	if lauf != null and not lauf.geschlagen.is_connected(_glocke):
		lauf.geschlagen.connect(_glocke)
	if lauf != null and lauf.schlaeft != _schlief:
		_schlief = lauf.schlaeft
		print("[%6.1f s] %s, Tag %d, x=%.0f" % [_zeit, "Es wird schwarz" if _schlief else "Er ist wieder wach", Spielstand.tag, hauptperson.global_position.x])
	if (get_tree().get_first_node_in_group("verrueckter") != null) != _er_da:
		_er_da = not _er_da
		_auftritte += 1 if _er_da else 0
		_auftritte_neubau += 1 if _er_da else 0
		print("[%6.1f s] Der Verrückte %s, Hauptperson bei x=%.0f" % [_zeit, "ist da" if _er_da else "ist weg", hauptperson.global_position.x if hauptperson != null else 0.0])
	for p in get_tree().get_nodes_in_group("pferd"):
		if (p as Pferd).vertraut and not _vertraut:
			_vertraut = true
			print("[%6.1f s] %s senkt den Kopf vor ihm, x=%.0f" % [_zeit, p.name, hauptperson.global_position.x])
	if _bis.is_valid_float() and hauptperson != null and hauptperson.global_position.x >= float(_bis):
		print("[%6.1f s] Ziel erreicht bei x=%.0f" % [_zeit, hauptperson.global_position.x])
		_ende(0)
		return
	# Nur kurz vor einem Bild wird gezeichnet, das spart viel Zeit.
	# Braucht --fixed-fps und fällt weg, falls das Spiel je GPU-Partikel bekommt.
	if not _bilder.is_empty():
		RenderingServer.render_loop_enabled = _zeit - _letztes_bild >= _abstand - 0.1
	if not _bilder.is_empty() and _zeit - _letztes_bild >= _abstand:
		_letztes_bild = _zeit
		_foto(hauptperson)
	_bot.bummelt = _bummelt and _zeit >= _erst
	if _bummelt and _zeit > _erst + _bummelzeit:
		_bummelt = false
		_bot.bummelt = false
		print("[%6.1f s] Schluss mit Bummeln in %s" % [_zeit, _letzte_szene])
	if _bummelt and _letzte_szene in ["stadt", "daheim", "wieder", "terrasse", "neubau", "land", "zurueck"] and hauptperson != null:
		_von = minf(_von, hauptperson.global_position.x)
		_weit = maxf(_weit, hauptperson.global_position.x)
		if hauptperson.global_position.y > 215.0:
			print("FEHLER: Die Hauptperson ist aus der Straße gefallen: ", hauptperson.global_position)
			_ende(1)
			return
		if _zeit > _hoechstens:
			print("[%6.1f s] Genug gebummelt, x von %.0f bis %.0f, noch nicht entdeckt: %s" % [_zeit, _von, _weit, _uebrig])
			_ende(0)
			return
	if _zeit > _hoechstens:
		print("[%6.1f s] ABBRUCH in %s, Hauptperson: %s" % [_zeit, _letzte_szene, hauptperson.global_position if hauptperson != null else Vector2.ZERO])
		if hauptperson != null:
			print("Zustand %d, steuerbar %s, geduckt %s, Hände voll %s" % [hauptperson.zustand, hauptperson.steuerbar, hauptperson.geduckt, hauptperson.haende_voll])
		var aufzug := get_tree().root.find_child("Aufzug", true, false) as Aufzug
		if aufzug != null:
			print("Aufzug: Stand %.0f, %d Steine im Korb, trägt einen: %s, nächster bei %s" % [aufzug.stand, aufzug.steine_im_korb(), aufzug.traegt_stein(), aufzug.naechster_stein()])
		_ende(1)


func _bei_stoerung(welche: String) -> void:
	_stoerungen.append(welche)
	var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
	print("[%6.1f s] Störung: %s, Hauptperson bei x=%.0f" % [_zeit, welche, hauptperson.global_position.x])


func _bei_entdeckung(welche: String) -> void:
	if welche in _uebrig:
		_uebrig.erase(welche)
		var hauptperson := get_tree().get_first_node_in_group("hauptperson") as Hauptperson
		print("[%6.1f s] Entdeckt: %s, Hauptperson bei x=%.0f, noch %d" % [_zeit, welche, hauptperson.global_position.x, _uebrig.size()])


func _foto(hauptperson: Hauptperson) -> void:
	await RenderingServer.frame_post_draw
	var bild := get_viewport().get_texture().get_image()
	var wo := "%s_%04d" % [_haupt.aktueller_name, int(hauptperson.global_position.x) if hauptperson != null else 0]
	bild.save_png("%s/%03d_%s.png" % [_bilder, _nummer, wo])
	_nummer += 1


func _ende(wert: int) -> void:
	set_process(false)
	RenderingServer.render_loop_enabled = true
	_bot.aktiv = false
	_bot.alles_los()
	if not _haupt.is_inside_tree():
		_haupt.free()
	await Klang.still()
	get_tree().quit(wert)


func _glocke() -> void:
	print("[%6.1f s] Die Glocke schlägt" % _zeit)
