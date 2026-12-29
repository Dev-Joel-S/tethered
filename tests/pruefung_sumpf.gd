class_name PruefungSumpf
extends RefCounted
## Prüfungen für den Sumpf. Laufen in pruefung.gd mit, zum Beispiel mit --nur=wellen,floss

var _p: Node


func _init(pruefung: Node) -> void:
	_p = pruefung


func teile() -> Dictionary:
	return {
		"wellen": _wellen, "floss": _floss, "planke": _planke, "auf_dem_see": _auf_dem_see, "mitfahren": _mitfahren,
		"schwimmen": _schwimmen,
		"wuermchen": _wuermchen, "rohre": _rohre, "sumpfnacht": _sumpfnacht,
	}


func _stelle(gebiet: Gebiet, x: float, y := 199.0, bilder := 20) -> void:
	await _p._stelle(gebiet.hauptperson, x, y)
	await _p._bilder(bilder)


## Wer im Wasser stillsteht, den gibt es für die Tiere nicht. Wer rennt, den finden sie. Ein Stein lenkt sie ab.
func _wellen() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	var tier := gebiet.get_node("Figuren/Brocken1") as Brocken
	var gebissen := [0]
	tier.erwischt.connect(func(_r: float) -> void: gebissen[0] += 1)
	# Auch eine Ente, die daneben landet, weckt es. Hier geht es nur um ihn.
	for ente: String in ["Ente1", "Ente2"]:
		gebiet.get_node("Figuren/" + ente).free()
	await _stelle(gebiet, 1190.0, 212.0, 1200)
	_p.pruefe(tier.was_es_tut() in ["Liegt", "Schaut"] and gebissen[0] == 0, "er steht nur da, und das Tier tut: %s" % tier.was_es_tut())
	# Ein Stein weit weg von ihm: Es geht dorthin und nicht zu ihm.
	var weg := 0.0
	for i in 500:
		if i % 25 == 0:
			tier.welle(1297.0, 3.0)
		await _p.get_tree().physics_frame
		weg = maxf(weg, tier.global_position.x)
	_p.pruefe(weg > 1235.0, "der Stein lockt es nicht weg: bis x %d" % weg)
	_p.pruefe(gebissen[0] == 0, "es hat ihn erwischt, obwohl er stillsteht")
	await _p._bilder(2400)
	_p.pruefe(tier.was_es_tut() == "Liegt" and absf(tier.global_position.x - 1226.0) < 12.0, "es legt sich nicht wieder hin: %s bei %d" % [tier.was_es_tut(), tier.global_position.x])
	# Rennt er vor seinem Maul hin und her, schnappt es zu. Danach wacht er am letzten Schlafplatz auf.
	await _stelle(gebiet, 1160.0, 212.0)
	var schaut := false
	for i in 1500:
		var tut := tier.was_es_tut()
		schaut = schaut or tut in ["Schaut", "Erhebt", "Horcht"]
		if gebissen[0] > 0:
			break
		if er.zustand == Hauptperson.FREI:
			Input.action_press("rechts" if i % 80 < 40 else "links")
			Input.action_release("links" if i % 80 < 40 else "rechts")
		await _p.get_tree().physics_frame
	Input.action_release("rechts")
	Input.action_release("links")
	_p.pruefe(gebissen[0] == 1 and schaut, "es warnt nicht oder schnappt nie zu: %s" % tier.was_es_tut())
	await _p._bilder(700)
	_p.pruefe(absf(er.global_position.x - 590.0) < 60.0 and er.is_visible_in_tree(), "danach wacht er nicht am Boot auf, x %d" % er.global_position.x)
	_p.pruefe(tier.was_es_tut() == "Liegt", "am nächsten Tag ist das Tier noch wach: %s, unruhig %.2f, Tag %d" % [tier.was_es_tut(), tier.wie_unruhig(), Spielstand.tag])
	await _p._zu(gebiet)


## Mit der Stange geht es schnell und laut, mit der Hand langsam und leise. Unter dem Stamm muss er sich ducken.
func _floss() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	var floss := gebiet.get_node("Welt/Floss1") as Floss
	var tier := gebiet.get_node("Figuren/Kanaltier1") as Brocken
	await _stelle(gebiet, 3535.0)
	_p.pruefe(floss.drauf() and floss.tempo == 0.0, "er steht nicht auf dem Floß")
	await _p._druck("hochziehen")
	await _p._bilder(90)
	_p.pruefe(floss.tempo > 15.0 and floss.global_position.x > 3545.0 and floss.drauf(), "das Floß fährt nicht: %.1f" % floss.tempo)
	_p.pruefe(er.zustand == Hauptperson.FREI, "nach dem Stoß ist er nicht frei")
	# Aufrecht bleibt er am Stamm hängen, das Floß fährt ohne ihn weiter.
	for i in 6:
		await _p._druck("hochziehen")
		await _p._bilder(75)
	_p.pruefe(er.global_position.x < 3650.0 and floss.global_position.x > 3700.0, "er fährt aufrecht unter dem Stamm durch: %d, Floß %d" % [er.global_position.x, floss.global_position.x])
	floss.neuer_tag()
	_p.pruefe(absf(floss.global_position.x - 3535.0) < 1.0, "am nächsten Tag ist das Floß nicht wieder da")
	await _stelle(gebiet, 3535.0)
	Input.action_press("ducken")
	for i in 1500:
		Input.action_press("hochziehen")
		await _p.get_tree().physics_frame
		Input.action_release("hochziehen")
		if floss.global_position.x > 3930.0:
			break
	Input.action_release("ducken")
	_p.pruefe(floss.drauf() and floss.global_position.x > 3930.0, "geduckt kommt er nicht durch: %d, Floß %d" % [er.global_position.x, floss.global_position.x])
	_p.pruefe(tier.wie_unruhig() < 0.4 and tier.was_es_tut() == "Liegt", "das leise Paddeln weckt das Tier: %.2f" % tier.wie_unruhig())
	var unruhig := 0.0
	for i in 5:
		await _p._druck("hochziehen")
		await _p._bilder(72)
		unruhig = maxf(unruhig, tier.wie_unruhig())
	_p.pruefe(unruhig > 0.5, "viele Stöße hintereinander stören es nicht: %.2f" % unruhig)
	await _p._zu(gebiet)


## Er legt die Planke über die Lücke, geht hinüber und nimmt sie von drüben mit. Im Wasser verliert er sie.
func _planke() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	var planke := gebiet.get_node("Welt/Planke1") as Planke
	var luecke1 := (gebiet.get_node("Welt/Luecke1") as Node2D).global_position
	var luecke2 := (gebiet.get_node("Welt/Luecke2") as Node2D).global_position
	await _stelle(gebiet, luecke1.x, 186.0)
	_p.pruefe(er.is_on_floor() and absf(er.global_position.y - luecke1.y) < 2.0, "die erste Planke trägt nicht")
	await _p._druck("hochziehen")
	_p.pruefe(not planke.getragen, "er hebt die Planke hoch, auf der er steht")
	await _stelle(gebiet, luecke1.x + 72.0, 186.0)
	await _p._druck("hochziehen")
	_p.pruefe(planke.getragen and er.haende_voll, "von der Seite bekommt er sie nicht")
	Input.action_press("rechts")
	var schnell := 0.0
	for i in 60:
		await _p.get_tree().physics_frame
		schnell = maxf(schnell, er.velocity.x)
	Input.action_release("rechts")
	_p.pruefe(schnell > 30.0 and schnell < 90.0, "mit der Planke rennt er: %.0f" % schnell)
	await _stelle(gebiet, luecke2.x - 66.0, 186.0)
	await _p._druck("hochziehen")
	await _p._bilder(20)
	_p.pruefe(not planke.getragen and planke.global_position.distance_to(luecke2) < 1.0 and not er.haende_voll, "sie liegt nicht über der zweiten Lücke")
	Input.action_press("rechts")
	await _p._bilder(120)
	Input.action_release("rechts")
	_p.pruefe(er.global_position.x > luecke2.x + 60.0 and er.global_position.y < 190.0, "er kommt nicht darüber: %s" % er.global_position)
	await _stelle(gebiet, luecke2.x + 70.0, 186.0)
	await _p._druck("hochziehen")
	_p.pruefe(planke.getragen, "von drüben holt er sie nicht nach")
	await _stelle(gebiet, luecke2.x, 206.0, 60)
	_p.pruefe(not planke.getragen and not er.haende_voll and planke.global_position.distance_to(luecke2) < 1.0, "im Wasser ist die Planke weg: %s" % planke.global_position)
	await _p._zu(gebiet)


## Steht er still auf dem Rücken, bringt ihn das alte Tier hinüber. In der Mitte kommt einmal die Musik.
func _auf_dem_see() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	var alt := gebiet.get_node("Figuren/Alter") as Brocken
	var see := gebiet.get_node("AufDemSee") as AufDemSee
	await _stelle(gebiet, alt.global_position.x - 4.0, 180.0, 60)
	_p.pruefe(alt.auf_dem_ruecken(), "er steht nicht auf dem Rücken")
	var kam := false
	var still := false
	var haltung := {}
	var spuren := {}
	var eng := ""
	var leer := ""
	for i in 9000:
		await _p.get_tree().physics_frame
		haltung[er.koerper.animation] = see.seit
		for b: Brocken in _p.get_tree().get_nodes_in_group("brocken"):
			if b.traegt or b.spur == 0:
				continue
			var weg := absf(b.global_position.x - alt.global_position.x)
			var tut := String(b.weicht_aus())
			if tut == "Daneben":
				spuren[b.name] = b.z_index > alt.z_index
			# Auf gleicher Höhe schwimmt es davor oder dahinter, oder es ist noch unter Wasser.
			if weg < 100.0 and alt.unterwegs() and not see.alles_still() and tut in ["", "Kommt", "WiederAuf"] and b.was_es_tut() != "Liegt":
				eng = "%s %s bei %d" % [b.name, tut, weg]
			if see.seit > 14.0 and see.seit < 23.0 and tut != "" and weg < 300.0:
				leer = "%s %s" % [b.name, tut]
		kam = kam or see.im_gange()
		still = still or see.alles_still()
		if alt.global_position.x > alt.wo.y - 4.0:
			break
	_p.pruefe(alt.global_position.x > alt.wo.y - 4.0 and alt.auf_dem_ruecken(), "es bringt ihn nicht hinüber: %d von %d" % [alt.global_position.x, alt.wo.y])
	_p.pruefe(kam and still and Spielstand.welt.has("auf_dem_see"), "auf dem See passiert nichts: %s %s" % [kam, still])
	_p.pruefe(haltung.has("schwanken") and haltung.has("sitzfahrt") and haltung.has("hochsehen"), "er schwankt nicht mit, sitzt nicht oder sieht nicht hoch: %s" % [haltung])
	_p.pruefe(haltung.get("schwanken", 99.0) < 9.0 and haltung.get("hochsehen", 0.0) > 40.0, "er setzt sich zu spät oder schaut zu früh wieder weg: %s" % [haltung])
	_p.pruefe(spuren.size() == 3 and true in spuren.values() and false in spuren.values(), "die anderen ziehen nicht davor und dahinter vorbei: %s" % [spuren])
	_p.pruefe(eng == "", "eins ist mitten im alten Tier: %s" % eng)
	_p.pruefe(leer == "", "in der leeren Stelle schwimmt etwas vorbei: %s" % leer)
	await _p._bilder(3000)
	_p.pruefe(not see.im_gange() and not see.alles_still(), "der See bleibt danach still")
	_p.pruefe((gebiet.get_node("Hintergrund/Mitte") as CanvasItem).is_visible_in_tree(), "die Bäume kommen nicht zurück")
	_p.pruefe(er.zustand == Hauptperson.FREI and er.steuerbar, "er kann sich nicht bewegen")
	await _p._zu(gebiet)
	# Beim zweiten Mal ist es nur noch ein ruhiger Weg.
	gebiet = await _p._oeffne("sumpf")
	Spielstand.welt["auf_dem_see"] = true
	alt = gebiet.get_node("Figuren/Alter") as Brocken
	see = gebiet.get_node("AufDemSee") as AufDemSee
	await _stelle(gebiet, alt.global_position.x - 4.0, 180.0, 900)
	_p.pruefe(alt.unterwegs() and not see.im_gange(), "beim zweiten Mal fängt es wieder an")
	await _p._zu(gebiet)


## Auf dem Rücken hat er seine eigene Haltung, aber was der Spieler drückt, gilt sofort.
func _mitfahren() -> void:
	for taste: String in ["rechts", "springen", "ducken", "links"]:
		var gebiet: Gebiet = await _p._oeffne("sumpf")
		Spielstand.welt["auf_dem_see"] = true
		var er := gebiet.hauptperson
		var alt := gebiet.get_node("Figuren/Alter") as Brocken
		await _stelle(gebiet, alt.global_position.x - 6.0, 180.0, 60)
		await _p._bilder(300)
		_p.pruefe(alt.unterwegs() and er.koerper.animation == "schwanken", "er schwankt nicht mit: %s" % er.koerper.animation)
		await _p._bilder(480)
		_p.pruefe(er.koerper.animation == "sitzfahrt", "er setzt sich nicht hin: %s" % er.koerper.animation)
		var vorher := er.global_position - alt.global_position
		Input.action_press(taste)
		await _p._bilder(4)
		var weg := (er.global_position - alt.global_position - vorher).length()
		await _p._bilder(8)
		var danach := String(er.koerper.animation)
		Input.action_release(taste)
		_p.pruefe(weg > 0.6 or taste == "ducken", "%s wirkt nicht sofort: %.1f" % [taste, weg])
		_p.pruefe(danach not in ["sitzfahrt", "hinhocken", "schwanken"], "%s, und er sitzt noch: %s" % [taste, danach])
		await _p._bilder(90)
		_p.pruefe(alt.auf_dem_ruecken(), "nach %s ist er nicht mehr auf dem Rücken" % taste)
		# Danach steht er wieder und setzt sich nach einer Weile noch einmal.
		for i in 1500:
			if er.koerper.animation == "sitzfahrt":
				break
			await _p.get_tree().physics_frame
		_p.pruefe(er.koerper.animation == "sitzfahrt", "nach %s setzt er sich nicht wieder: %s, %s" % [taste, er.koerper.animation, alt.was_es_tut()])
		await _p._zu(gebiet)


## Im tiefen Wasser schwimmt er. Unten geht ihm die Luft aus, und ans Ufer kommt er immer.
func _schwimmen() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	for n in ["Kanaltier1", "Kanaltier2"]:
		(gebiet.get_node("Figuren/" + n) as Brocken).pause = true
	await _stelle(gebiet, 3600.0, 214.0, 90)
	_p.pruefe(er.zustand == Hauptperson.SCHWIMMT, "er schwimmt nicht")
	var oben := er.global_position.y
	Input.action_press("ducken")
	await _p._bilder(120)
	_p.pruefe(er.global_position.y > oben + 10.0, "er taucht nicht")
	var luft := er.luft
	await _p._bilder(120)
	_p.pruefe(er.luft < luft, "unter Wasser verliert er keine Luft")
	Input.action_release("ducken")
	Input.action_press("springen")
	await _p._bilder(120)
	Input.action_release("springen")
	await _p._bilder(240)
	_p.pruefe(er.luft == 1.0 and absf(er.global_position.y - oben) < 8.0, "oben bekommt er keine Luft: %.2f" % er.luft)
	Input.action_press("rechts")
	for i in 2400:
		await _p.get_tree().physics_frame
		if er.global_position.x > 4600.0:
			break
	Input.action_release("rechts")
	_p.pruefe(er.global_position.x > 4600.0 and er.zustand == Hauptperson.FREI, "schwimmend kommt er nicht ans Ufer: %s" % er.global_position)
	await _p._zu(gebiet)


## Steht er still, blinken nach einer Weile alle zusammen und ziehen weiter. Läuft er herum, nicht.
func _wuermchen() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var tiere := gebiet.get_node("Welt/Wuermchen") as Gluehwuermchen
	var x: float = tiere.plaetze[0].x
	await _stelle(gebiet, x)
	for i in 900:
		Input.action_press("rechts" if i % 60 < 30 else "links")
		Input.action_release("links" if i % 60 < 30 else "rechts")
		await _p.get_tree().physics_frame
	Input.action_release("rechts")
	Input.action_release("links")
	_p.pruefe(tiere.platz == 0 and tiere.einig < 0.8, "sie blinken zusammen, obwohl er herumläuft: %.2f" % tiere.einig)
	var bilder := 0
	for i in 2400:
		await _p.get_tree().physics_frame
		bilder = i
		if tiere.platz > 0:
			break
	_p.pruefe(tiere.platz == 1 and bilder > 200 and bilder < 1800, "sie einigen sich nicht: Platz %d nach %d Bildern" % [tiere.platz, bilder])
	# Läuft er an allen vorbei, holen sie ihn ein, und am letzten Platz ist Schluss.
	await _stelle(gebiet, tiere.plaetze[-1].x + 60.0, 190.0, 300)
	_p.pruefe(tiere.platz == tiere.plaetze.size() - 1, "sie bleiben zurück: %d" % tiere.platz)
	await _p._zu(gebiet)


## Er bläst nach, was die Frösche rufen. Ein falscher Ton, und sie sind eine Weile still.
func _rohre() -> void:
	var gebiet: Gebiet = await _p._oeffne("sumpf")
	var er := gebiet.hauptperson
	var rohre := gebiet.get_node("Welt/Rohre") as Rohrspiel
	await _stelle(gebiet, rohre.global_position.x - 20.0, 149.0)
	await _p._druck("hochziehen")
	await _p._bilder(5)
	_p.pruefe(rohre.ist_dabei(), "er fängt nicht an")
	await _bis_dran(rohre)
	await _waehle(rohre, (rohre.dran() + 1) % 5)
	await _p._druck("hochziehen")
	_p.pruefe(rohre.runde == 0 and rohre.dran() == -1, "ein falscher Ton stört niemanden")
	for ton in 40:
		await _bis_dran(rohre)
		if rohre.dran() < 0:
			break
		await _waehle(rohre, rohre.dran())
		await _p._druck("hochziehen")
		await _p._bilder(8)
	_p.pruefe(rohre.runde == 4 and rohre.im_wechsel(), "am Ende rufen sie nicht zusammen: Runde %d" % rohre.runde)
	await _p._druck("ducken")
	await _p._bilder(5)
	_p.pruefe(not rohre.ist_dabei() and er.zustand == Hauptperson.FREI, "er kommt nicht weg")
	await _p._zu(gebiet)


func _bis_dran(rohre: Rohrspiel) -> void:
	for i in 600:
		if rohre.dran() >= 0 or rohre.im_wechsel():
			return
		await _p.get_tree().physics_frame


func _waehle(rohre: Rohrspiel, was: int) -> void:
	for i in 6:
		if rohre.wahl == was:
			return
		await _p._druck("rechts" if rohre.wahl < was else "links")
		await _p._bilder(2)


## An allen vier Plätzen kann er schlafen. Lädt man danach, wacht er dort auf.
func _sumpfnacht() -> void:
	for n in 4:
		var gebiet: Gebiet = await _p._oeffne("sumpf")
		var er := gebiet.hauptperson
		var bett := gebiet.get_node("Welt/Bett%d" % (n + 1)) as Schlafplatz
		await _stelle(gebiet, bett.global_position.x, bett.global_position.y - 1.0, 40)
		var tag: int = Spielstand.tag
		await _p._druck("hochziehen")
		for i in 7200:
			await _p.get_tree().physics_frame
			if Spielstand.tag > tag and er.zustand == Hauptperson.FREI:
				break
		_p.pruefe(Spielstand.tag == tag + 1 and Spielstand.schlaf_szene == "sumpf" and Spielstand.schlaf_platz == bett.name, "an Platz %d schläft er nicht: %s %s" % [n + 1, Spielstand.schlaf_szene, Spielstand.schlaf_platz])
		_p.pruefe(er.zustand == Hauptperson.FREI and absf(er.global_position.x - bett.global_position.x) < 60.0, "nach der Nacht steht er bei %s" % er.global_position)
		await _p._zu(gebiet)
