params [
    ["_logic", objNull, [objNull]],
    ["_units", [], [[]]],
    ["_activated", true, [true]]
];

if (isNull _logic) exitWith { true };

private _freq   = _logic getVariable ["FrequencyMHz", 50.0];
private _bw     = _logic getVariable ["BandwidthMHz", 40.0];
private _pwr    = _logic getVariable ["PowerDbm", 47];
private _radius = _logic getVariable ["JamRadiusM", 1500];
private _mode   = _logic getVariable ["JamMode", "BARRAGE"];
private _active = _logic getVariable ["Active", true];

if (!_activated || !_active) exitWith {
    private _jList = missionNamespace getVariable ["FF_EW_Jammers", []];
    private _rem = [];
    if (!isNull (attachedTo _logic)) then {
        _rem pushBack (attachedTo _logic);
        [attachedTo _logic] call FF_fnc_removeEmitter;
    } else {
        _rem pushBack _logic;
        [_logic] call FF_fnc_removeEmitter;
    };
    { _rem pushBack _x; [_x] call FF_fnc_removeEmitter; } forEach _units;
    { _x setVariable ["FF_EW_Jammer", nil, true]; } forEach _rem;
    _jList = _jList select { !isNull _x && !(_x in _rem) };
    missionNamespace setVariable ["FF_EW_Jammers", _jList, true];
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

private _label = switch (toUpper _mode) do {
    case "SPOT":  { "EW_JAM_SPOT" };
    case "SWEEP": { "EW_JAM_SWEEP" };
    default       { "EW_JAMMER" };
};

private _jList = missionNamespace getVariable ["FF_EW_Jammers", []];
{
    [_x, _freq max 0.1, _pwr, _bw max 0.05, _label, _pwr + 6, _pwr - 6] call FF_fnc_registerEmitter;
    _x setVariable ["FF_EW_Jammer", [_freq max 0.1, _bw max 0.05, _pwr, _radius max 10, toUpper _mode], true];
    _jList pushBackUnique _x;
} forEach _targets;
_jList = _jList select { !isNull _x };
missionNamespace setVariable ["FF_EW_Jammers", _jList, true];

true
