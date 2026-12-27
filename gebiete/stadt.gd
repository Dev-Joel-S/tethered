extends Gebiet
## Seine Stadt. Alle gehen ihrem Tag nach. Nach dem Gespräch mit der Nachbarin endet der Abschnitt.

## Abstand der Glockenschläge in Sekunden.
@export var glocke_alle := 24.0
## Wer das letzte Gespräch führt.
@export var letztes_gespraech := "nachbarin"

var _bis_glocke := 9.0


func _bereit() -> void:
	Dialog.beendet.connect(_nach_gespraech)


func _physics_process(delta: float) -> void:
	super(delta)
	_bis_glocke -= delta
	if _bis_glocke <= 0.0:
		_bis_glocke = glocke_alle
		_glockenschlag()


## Mit dem Schlag geht ein Zug durch alle Fäden zugleich. Niemand schaut auf.
func _glockenschlag() -> void:
	Klang.spiele("stadt_glocke", -13.0)
	for b in get_tree().get_nodes_in_group("bewohner"):
		(b as Npc).ruck()


func _nach_gespraech(welches: String) -> void:
	if welches != letztes_gespraech or verlassen:
		return
	verlassen = true
	await warte(1.3)
	held.steuerbar = false
	await warte(0.8)
	# Der Blick folgt den Fäden nach oben, bis nichts mehr da ist.
	kamera.schaue_auf(kamera.global_position + Vector2(0.0, -250.0), 1.0, 7.0)
	Klang.umgebung("", 7.0)
	await warte(6.2)
	weiter.emit("ende", Color(0.03, 0.035, 0.045), 2.2, 1.6)
