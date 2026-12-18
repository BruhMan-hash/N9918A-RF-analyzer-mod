params [["_target", objNull, [objNull]], ["_connect", true, [true]]];
if (!hasInterface) exitWith {};

if (!_connect || isNull _target) exitWith {
    uiNamespace setVariable ["FF_DUT_Target", objNull];
    hint "FieldFox RF Test Cable disconnected.";
};

uiNamespace setVariable ["FF_DUT_Target", _target];
private _name = getText (configFile >> "CfgVehicles" >> (typeOf _target) >> "displayName");
if (_name == "") then { _name = typeOf _target; };
hint format ["FieldFox connected to %1 RF port.", _name];
[] call FF_fnc_uiHandler;
