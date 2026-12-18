params [["_player", objNull, [objNull]]];
if (!hasInterface || isNull _player) exitWith {};
if !("Item_FieldFox_Battery" in (items _player)) exitWith {
    hint "No spare FieldFox battery available.";
};

_player removeItem "Item_FieldFox_Battery";
uiNamespace setVariable ["FF_BatteryPct", 100.0];
"fieldfox" callExtension ["set_power", [true]];
hint "FieldFox battery swapped (100%).";
