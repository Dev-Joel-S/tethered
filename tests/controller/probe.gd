extends Node
## Schreibt mit, was das Spiel von den Controllern mitbekommt. Gestartet wird das von pruefe.py.

const AKTIONEN: Array[String] = [
	"links", "rechts", "springen", "ducken", "hochziehen", "bestaetigen", "pause", "menue_ok",
	"katze_links", "katze_rechts", "katze_springen", "katze_ducken", "katze_machen",
]
var _vorher := ""


func _ready() -> void:
	var menue: Menue = (load("res://ui/menue.tscn") as PackedScene).instantiate()
	add_child(menue)
	process_mode = Node.PROCESS_MODE_ALWAYS
	for a in OS.get_cmdline_user_args():
		if a == "--fragen":
			menue.oeffnen()
			for aktion: String in ["menue_runter", "menue_ok"]:
				for an: bool in [true, false]:
					var e := InputEventAction.new()
					e.action = aktion
					e.pressed = an
					Input.parse_input_event(e)
				await get_tree().process_frame
			await get_tree().process_frame
			print("FRAGT ", (menue.get_node("Frage") as Control).visible)
	Eingabe.geaendert.connect(func() -> void: print("ZUZWEIT ", Eingabe.zu_zweit(), " offen ", menue.visible))
	for p in Input.get_connected_joypads():
		print("PAD ", Input.get_joy_name(p))
	print("BEREIT")


func _process(_delta: float) -> void:
	var an: Array[String] = []
	for a in AKTIONEN:
		if Input.is_action_pressed(a):
			an.append(a)
	var jetzt := " ".join(an)
	if jetzt != _vorher:
		_vorher = jetzt
		print("AN ", jetzt)
