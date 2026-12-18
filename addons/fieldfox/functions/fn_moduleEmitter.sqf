params [
    ["_logic", objNull, [objNull]],
    ["_units", [], [[]]],
    ["_activated", true, [true]]
];

if (isNull _logic) exitWith { true };

private _preset = toUpper (_logic getVariable ["Preset", "CUSTOM"]);
private _freq   = _logic getVariable ["FrequencyMHz", 156.5];
private _avg    = _logic getVariable ["PowerDbm", 40];
private _peak   = _logic getVariable ["PowerPeakDbm", _avg];
private _min    = _logic getVariable ["PowerMinDbm", _avg];
private _bw     = _logic getVariable ["BandwidthMHz", 2.0];
private _type   = _logic getVariable ["EmitterType", "EW_JAMMER"];
private _active = _logic getVariable ["Active", true];

switch (_preset) do {
    case "BLUETOOTH": {
        _freq = 2402.0;
        _avg  = 4.0;
        _peak = 10.0;
        _min  = -2.0;
        _bw   = 1.0;
        _type = "FHSS";
    };
    case "WIFI_24": {
        _freq = 2437.0;
        _avg  = 20.0;
        _peak = 26.0;
        _min  = 14.0;
        _bw   = 20.0;
        _type = "WIFI";
    };
    case "WIFI_5": {
        _freq = 5180.0;
        _avg  = 23.0;
        _peak = 29.0;
        _min  = 16.0;
        _bw   = 40.0;
        _type = "WIFI";
    };
    case "CELL_TOWER": {
        _freq = 1930.0;
        _avg  = 46.0;
        _peak = 52.0;
        _min  = 40.0;
        _bw   = 20.0;
        _type = "LTE";
    };
};

if (!_activated || !_active) exitWith {
    if (!isNull (attachedTo _logic)) then {
        [attachedTo _logic] call FF_fnc_removeEmitter;
    } else {
        [_logic] call FF_fnc_removeEmitter;
    };
    { [_x] call FF_fnc_removeEmitter; } forEach _units;
    true
};

private _targets = [];
if (!isNull (attachedTo _logic)) then {
    _targets pushBack (attachedTo _logic);
};
if (_units isNotEqualTo []) then {
    _targets append _units;
};
if (_targets isEqualTo []) then {
    _targets pushBack _logic;
};

{
    [_x, _freq, _avg, _bw, _type, _peak, _min] call FF_fnc_registerEmitter;
} forEach _targets;

true
