"""Corrects the part records against published specs and the build photos. parts_patch.py IN OUT"""
import json, sys
d = json.load(open(sys.argv[1])); P = {p["id"]: p for p in d["parts"]}
PH = "Placed and sized from the build photos"; 
def up(i, src, **k):
    p = P.setdefault(i, {"id": i}); p.update(k); p["src"] = src; p.pop("objects", None)
for p in d["parts"]: p.pop("objects", None); p["src"] = PH
TRANSIT = "Overall sizes: Transit 148 in high-roof guides; 148 in regular length is assumed, the site does not say"
up("van", TRANSIT, spec={"Overall length":"235.5 in","Overall height":"109.4 in","Body width":"81.3 in","Wheelbase":"147.6 in","Cargo length":"143.6 in","Cargo height":"81.5 in","Between wheel wells":"54.8 in"})
up("wells", TRANSIT, spec={"Between wheel wells":"54.8 in"})
up("tires", "Size from the cost sheet; diameter and width from tire dealers", function="All-terrain tread for dirt, sand and snow.", spec={"Size":"255/70R16","Overall diameter":"30.1 in","Section width":"10.2 in"})
up("battery", "Battle Born BB10012 spec sheet; two shown in the photos", function="Lithium iron phosphate with a built-in battery management system. The two are strapped to the bench over the wheel well and wired in parallel.", purpose="Stores the van's 12 V power: 200 Ah.", spec={"Each":"12.76 x 6.86 x 8.95 in","Weight":"31 lb each","Rated cycles":"3,000 to 5,000","Continuous":"100 A each"})
up("orion", "Size from Victron's Orion-Tr Smart manual (non-isolated page)", spec={"Output":"30 A, 360 W","Size":"186 x 130 x 80 mm"}, function="Takes power from the engine's alternator while driving and charges the house batteries at the right voltage.")
up("mppt", "Victron SmartSolar 100/30 manual", spec={"Solar input":"up to 100 V","Charge current":"30 A","Size":"186 x 130 x 70 mm","Weight":"1.3 kg"})
up("bmv", "Model from the cost sheet", spec={"Shunt":"500 A"})
up("fridge", "TruckFridge manual v2.4, section 7.4", function="Front-opening compressor fridge that runs straight off the batteries, built into the end of the counter.", spec={"Outside":"29.5 H x 20.25 W x 20.75 D in","Capacity":"119 L (4.2 cu ft)","Average use":"40 Ah per 24 h","Weight":"53 lb"})
up("solar", "Newpowa NPA180S-12H datasheet; the exact version bought is assumed", purpose="Charges the batteries whenever there is sun.", spec={"Each":"180 W, 58.35 x 26.57 x 1.38 in","Weight":"24.4 lb each","Array":"360 W"})
up("thinsulate", "Rolls from the cost sheet; thickness and R-value as listed by a retailer", function="Fibre batts glued to the steel with 3M 90 spray, black face showing.", spec={"Thickness":"1.5 in","R-value":"5.2","Bought":"60 ft x 60 in"})
up("fan", "MaxxAir catalog for airflow; retailer for the opening", function="Reversible 10-speed roof fan under a rain lid, so it can run in the wet.", spec={"Roof opening":"14 x 14 in","Airflow":"over 900 CFM (product line)"})
up("bed-frame", "Bill of materials in the build journal; height scaled from a photo", name="Bed frame: 8020 rails and IKEA SKORVA beams", purpose="Carries the bed lengthwise over the gear garage.", function="Aluminium rails run along each wall. Galvanised SKORVA beams cross between them and hold the slats.", spec={"Clear height below":"about 34 in (from photo)"})
up("slats", "Build journal", name="IKEA bed slats", spec={"Slats":"curved birch, two columns"})
up("mattress", "Cost sheet; queen size standard", spec={"Size":"queen, 60 x 80 in","Thickness":"10 in"}, function="Gel memory foam. Lies lengthwise, head toward the cab.")
up("bikes", PH, name="Mountain bike", purpose="The reason the bed is this high.", function="Rides nose-out with the front wheel off, clamped to the sill.", spec={})
up("fork-mounts", "Cost sheet and photos", function="Quick-release blocks bolted at the rear sill. The fork clamps in and the bike stands up on its own.", spec={"Axle":"9 x 100 mm quick release"})
up("tubs", PH, spec={}); up("net", PH)
up("water-tank", "Capacity from the cost sheet; shape from photos", function="White polyethylene tank that straddles the passenger-side wheel well, strapped to the frame.", purpose="Fresh water for the sink and rear sprayer.", spec={"Capacity":"32 US gal (121 L)","Water weight when full":"about 267 lb"})
up("pump", "Model from the cost sheet; rating from memory, not checked", spec={"Rating":"3.0 gal/min, 55 psi"}); up("accumulator", "Cost sheet", spec={"Size":"9.1 x 4.8 x 3.8 in"})
up("filter", "Cost sheet", spec={"Rated capacity":"50,000 gal"}, purpose="Filtered drinking water.", function="Inline filter on the plumbing board, between the pump and the tap.")
up("kitchen-cab", PH, spec={"Shown at":"54 in long, 21 in deep"}, function="Plywood cabinets in navy blue with bar handles, holding the sink and the fridge."); up("counter", PH, name="IKEA butcher-block countertop", spec={}, function="Oiled wood counter with the sink set into it."); up("sink", "Cost sheet", spec={"Size":"15 x 17 in","Steel":"16 gauge"}); up("stove", PH, spec={"Burners":"2"})
up("shelf", "Cost sheet and photos", purpose="Storage over the cab.", function="A bracket kit that puts a shelf above the seats, in the high roof's dead space.", spec={"Fits":"Transit medium and high roof"}, category="Storage")
up("lagun", PH, function="An aluminium leg on the passenger seat base. The arm swings and the top spins, so the desk meets the turned seat.", spec={}); up("swivel", PH)
up("rack", "Cost sheet and photos", spec={}); up("boards", PH, spec={}); up("weboost", "Cost sheet", spec={}); up("lightbar", PH); up("lights", "Cost sheet", spec={"Each":"3 W"}); up("co", "Cost sheet"); up("toilet", "Cost sheet", name="Camco 5.3 gal portable toilet", function="Two-part portable flush toilet. The lower tank lifts off to empty.", spec={"Tank":"5.3 gal"})
up("walls", PH, name="Wall steel, shiplap and birch panels", function="The van's own ribs and cut-outs, with shiplap beside the bed and a birch panel behind the galley."); up("ceiling", PH, function="Boards run front to back between the roof ribs, drilled for the lights and fan.", spec={}); up("floor", "Cost sheet", spec={"Layers":"minicell foam, 1/2 in birch ply, vinyl plank"})
up("bay", PH, function="A plywood bench over the driver-side wheel well. The chargers sit on its rear end, facing the doors."); up("busbar", "Cost sheet", spec={}); up("switch", "Cost sheet"); up("kilmat", "Cost sheet", spec={"Thickness":"50 mil","Bought":"25 sq ft"}); up("rear-shower", PH); up("rear-doors", PH, spec={}, function="Swing wide for the garage. The inner panels show their sound-deadening foil.")
up("cabling", "Cost sheet and photos", name="Wiring: 2/0 cable, marine duplex, lugs", category="Electrical", purpose="Carries power between everything.", function="2/0 cable links the batteries, switch and busbars. Thinner tinned marine wire feeds each circuit.", price=99+51+26+108+83+76+30+24, spec={"Main cable":"2/0 AWG","Branch wire":"10, 14 and 16 AWG duplex"}, journal="electricals")
d["parts"] = list(P.values()); json.dump(d, open(sys.argv[2], "w"), indent=1); print(len(d["parts"]), "parts;", "conversion modelled $", sum(p.get("price") or 0 for p in d["parts"] if p["id"] != "van"))
