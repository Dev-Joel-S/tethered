extends Gebiet
## Aufprall und Leere. Der Held liegt still, wacht auf, hält das Stück Faden und lässt es fallen.

## So lange liegt er reglos da, nur Wind.
@export var stille := 7.0

## "leere" überspringt das Aufwachen, nur für Testsprünge.
var einstieg := ""

var _stueck: Faden
var _in_der_hand := false


func _bereit() -> void:
	process_physics_priority = 20
	if einstieg == "leere":
		held.global_position.x = 230.0
		kamera.springen()
		Klang.umgebung("leere_schleife", 3.0)
	else:
		_aufwachen()


func _physics_process(delta: float) -> void:
	super(delta)
	if held.global_position.x < 96.0:
		held.global_position.x = 96.0
	if _in_der_hand:
		_stueck.global_position = held.global_position + held.koerper.position + held.koerper.hand()


func _aufwachen() -> void:
	held.fuehren()
	held.koerper.zeige(&"liegen")
	Klang.umgebung("wind_schleife", 1.0)
	await warte(stille)
	await _blinzeln(true)
	await warte(0.6)
	await _spiele(&"aufwachen")
	await warte(1.1)
	await _spiele(&"kopf_fassen")
	await warte(0.7)

	# Das abgerissene Stück. Kein Gegenstand, er lässt es einfach fallen.
	_stueck = (load("res://faden/faden.tscn") as PackedScene).instantiate()
	_stueck.oben_frei = true
	_stueck.laenge = 14.0
	_stueck.dicke = 2.0
	_stueck.abschnitte = 7
	_stueck.wind = 2.0
	_stueck.boden_y = 199.0
	_stueck.z_index = 12
	$Welt.add_child(_stueck)
	_in_der_hand = true
	_stueck.global_position = held.global_position + held.koerper.hand()
	await _spiele(&"faden_halten")
	await warte(2.4)
	held.koerper.spiele_neu(&"fallen_lassen")
	await warte(0.35)
	_in_der_hand = false
	_stueck.loslassen()
	await warte(2.2)
	await _blinzeln(false)
	await warte(0.5)
	await _spiele(&"aufstehen")
	held.freigeben()
	Klang.umgebung("leere_schleife", 9.0)


func _spiele(bewegung: StringName) -> Signal:
	held.koerper.spiele_neu(bewegung)
	return held.koerper.animation_finished


## Lider zu, Lider auf. Dazwischen wechselt die Kamera die Nähe.
func _blinzeln(nah: bool) -> void:
	var lider := $Lider/Flaeche as ColorRect
	await create_tween().tween_property(lider, "color:a", 1.0, 0.28).finished
	kamera.nah(nah)
	await warte(0.3)
	await create_tween().tween_property(lider, "color:a", 0.0, 0.7).finished
