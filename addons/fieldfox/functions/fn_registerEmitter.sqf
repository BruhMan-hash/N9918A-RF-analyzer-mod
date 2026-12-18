params [
    ["_target", objNull, [objNull]],
    ["_freqMHz", 156.5, [0]],
    ["_powerDbm", 40, [0]],
    ["_bwMHz", 2.0, [0]],
    ["_emitterType", "EW_JAMMER", [""]],
    ["_powerPeakDbm", nil],
    ["_powerMinDbm", nil]
];

if (isNull _target) exitWith { false };
private _avg = _powerDbm;
private _peak = if (isNil "_powerPeakDbm") then { _avg } else { _powerPeakDbm max _avg };
private _min = if (isNil "_powerMinDbm") then { _avg } else { _powerMinDbm min _avg };

_target setVariable ["FF_EW_Emitter", [_freqMHz max 0.01, _avg, _bwMHz max 0.001, _emitterType, _peak, _min], true];
if !(_target getVariable ["FF_EW_CleanupBound", false]) then {
    _target setVariable ["FF_EW_CleanupBound", true, false];
    _target addEventHandler ["Killed", {
        params ["_unit"];
        [_unit] call FF_fnc_removeEmitter;
        _unit setVariable ["FF_EW_Jammer", nil, true];
        private _jList = (missionNamespace getVariable ["FF_EW_Jammers", []]) select { !isNull _x && alive _x && _x != _unit };
        missionNamespace setVariable ["FF_EW_Jammers", _jList, true];
    }];
    _target addEventHandler ["Deleted", {
        params ["_entity"];
        [_entity] call FF_fnc_removeEmitter;
        _entity setVariable ["FF_EW_Jammer", nil, true];
        private _jList = (missionNamespace getVariable ["FF_EW_Jammers", []]) select { !isNull _x && _x != _entity };
        missionNamespace setVariable ["FF_EW_Jammers", _jList, true];
    }];
};
true
