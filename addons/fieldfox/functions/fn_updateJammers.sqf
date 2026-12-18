if (!hasInterface) exitWith {};
if (!alive player) exitWith {};

private _hasTFAR = isClass (configFile >> "CfgPatches" >> "tfar_core") || { !isNil "TFAR_fnc_getSwFrequency" };
private _hasACRE = isClass (configFile >> "CfgPatches" >> "acre_main") || { !isNil "acre_api_fnc_getCurrentRadio" };

private _jPool = (missionNamespace getVariable ["FF_EW_Jammers", []]) + (allMissionObjects "FF_Module_EW_Jammer") + (allMissionObjects "All");
private _jammers = [];
{
    if (!isNull _x && { alive _x } && { !isNil { _x getVariable "FF_EW_Jammer" } }) then {
        _jammers pushBackUnique _x;
    };
} forEach _jPool;

private _clearEffects = {
    player setVariable ["FF_JammerStrength", 0.0];
    if (_hasTFAR) then {
        if (player getVariable ["FF_TFAR_WasJammed", false]) then {
            player setVariable ["tf_receivingDistanceMultiplicator", player getVariable ["FF_TFAR_OrigRxMult", 1.0], false];
            player setVariable ["tf_sendingDistanceMultiplicator", player getVariable ["FF_TFAR_OrigTxMult", 1.0], true];
            player setVariable ["FF_TFAR_WasJammed", false];
        };
    };
    if (_hasACRE) then {
        if (player getVariable ["FF_ACRE_WasJammed", false]) then {
            private _origVol = player getVariable ["FF_ACRE_OrigGlobalVol", 1.0];
            if (!isNil "acre_api_fnc_setGlobalVolume") then {
                [_origVol] call acre_api_fnc_setGlobalVolume;
            };
            player setVariable ["FF_ACRE_WasJammed", false];
        };
    };
};

if (_jammers isEqualTo []) exitWith { call _clearEffects; };

// Collect player's active radio frequencies (MHz) for band-overlap check
private _activeFreqs = [];
if (_hasTFAR) then {
    if (!isNil "TFAR_fnc_getSwFrequency") then {
        private _swRadios = [];
        if (!isNil "TFAR_fnc_radiosList") then {
            _swRadios append (player call TFAR_fnc_radiosList);
        };
        if (!isNil "TFAR_fnc_activeSwRadio") then {
            private _sw = call TFAR_fnc_activeSwRadio;
            if (!isNil "_sw" && { !(_sw isEqualTo "") }) then { _swRadios pushBackUnique _sw; };
        };
        {
            private _fStr = _x call TFAR_fnc_getSwFrequency;
            private _fNum = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
            if (_fNum > 0) then { _activeFreqs pushBackUnique _fNum; };
        } forEach _swRadios;
    };
    if (!isNil "TFAR_fnc_activeLrRadio" && { !isNil "TFAR_fnc_getLrFrequency" }) then {
        private _lr = call TFAR_fnc_activeLrRadio;
        if (!isNil "_lr" && { !(_lr isEqualTo []) }) then {
            private _fStr = _lr call TFAR_fnc_getLrFrequency;
            private _fNum = if (_fStr isEqualType "") then { parseNumber _fStr } else { _fStr };
            if (_fNum > 0) then { _activeFreqs pushBack _fNum; };
        };
    };
};
if (_hasACRE && { !isNil "acre_api_fnc_getCurrentRadio" } && { !isNil "acre_api_fnc_getRadioChannel" }) then {
    private _rid = call acre_api_fnc_getCurrentRadio;
    if (!isNil "_rid" && { !(_rid isEqualTo "") } && { !isNil "acre_api_fnc_getPresetChannelField" }) then {
        private _ch = [_rid] call acre_api_fnc_getRadioChannel;
        private _preset = if (!isNil "acre_api_fnc_getPreset") then { [_rid] call acre_api_fnc_getPreset } else { "default" };
        private _baseType = if (!isNil "acre_api_fnc_getBaseRadio") then { [_rid] call acre_api_fnc_getBaseRadio } else { _rid };
        private _fVal = [_baseType, _preset, _ch, "frequencyRX"] call acre_api_fnc_getPresetChannelField;
        if (!isNil "_fVal" && { _fVal isEqualType 0 } && { _fVal > 0 }) then {
            _activeFreqs pushBack _fVal;
        };
    };
};

private _pEye = eyePos player;
private _tNow = diag_tickTime;
private _maxJam = 0.0;

{
    private _jData = _x getVariable "FF_EW_Jammer";
    _jData params [
        ["_jFreq", 50.0, [0]],
        ["_jBw", 40.0, [0]],
        ["_jPwr", 47, [0]],
        ["_jRad", 1500, [0]],
        ["_jMode", "BARRAGE", [""]]
    ];

    private _dist = (player distance _x) max 1.0;
    if (_dist <= _jRad) then {
        // Check frequency overlap with player's active radios
        private _freqHit = (_activeFreqs isEqualTo []);
        private _halfBw = (_jBw * 0.5) max 0.025;
        private _effFreq = _jFreq;
        if (_jMode == "SWEEP") then {
            private _ph = sin (_tNow * 1.8 * 57.2958);
            _effFreq = _jFreq + (_ph * _halfBw);
        };
        if (!_freqHit) then {
            {
                private _df = abs (_x - _effFreq);
                if (_jMode == "SWEEP") then {
                    if (_df <= ((_jBw * 0.25) max 2.0)) then { _freqHit = true; };
                } else {
                    if (_df <= _halfBw) then { _freqHit = true; };
                };
            } forEach _activeFreqs;
        };

        if (_freqHit) then {
            private _normDist = (_dist / (_jRad max 1.0)) min 1.0;
            private _pwrBonus = (((_jPwr - 30.0) / 30.0) max 0.2) min 1.5;
            private _str = ((1.0 - (_normDist * _normDist)) * _pwrBonus) max 0.0 min 1.0;
            // Terrain occlusion reduces jamming effectiveness
            if (terrainIntersectASL [_pEye, (getPosASL _x) vectorAdd [0, 0, 2.0]]) then {
                _str = _str * 0.45;
            };
            if (_str > _maxJam) then { _maxJam = _str; };
        };
    };
} forEach _jammers;

player setVariable ["FF_JammerStrength", _maxJam];

if (_maxJam <= 0.02) exitWith { call _clearEffects; };

// Apply TFAR interference (higher receiving multiplicator = heavy static/cutoff; lower sending multiplicator = shorter TX)
if (_hasTFAR) then {
    if !(player getVariable ["FF_TFAR_WasJammed", false]) then {
        player setVariable ["FF_TFAR_OrigRxMult", player getVariable ["tf_receivingDistanceMultiplicator", 1.0]];
        player setVariable ["FF_TFAR_OrigTxMult", player getVariable ["tf_sendingDistanceMultiplicator", 1.0]];
        player setVariable ["FF_TFAR_WasJammed", true];
    };
    // Scale aggressively so even close-range MP comms break up/block inside the jammer lobe
    private _rxMult = if (_maxJam >= 0.65) then { 1000.0 } else { 1.0 + (_maxJam * 400.0) };
    private _txMult = (1.0 - (_maxJam * 0.995)) max 0.002;
    player setVariable ["tf_receivingDistanceMultiplicator", _rxMult, false];
    player setVariable ["tf_sendingDistanceMultiplicator", _txMult, true];
};

// Apply ACRE2 interference (volume attenuation + static drop-out proportional to jammer strength)
if (_hasACRE && { !isNil "acre_api_fnc_setGlobalVolume" }) then {
    if !(player getVariable ["FF_ACRE_WasJammed", false]) then {
        private _curVol = if (!isNil "acre_api_fnc_getGlobalVolume") then { call acre_api_fnc_getGlobalVolume } else { 1.0 };
        player setVariable ["FF_ACRE_OrigGlobalVol", _curVol];
        player setVariable ["FF_ACRE_WasJammed", true];
    };
    private _origVol = player getVariable ["FF_ACRE_OrigGlobalVol", 1.0];
    private _drop = if (_maxJam >= 0.65 || { (random 1.0) < (_maxJam * 0.75) }) then { 0.0 } else { (1.0 - (_maxJam * 0.92)) max 0.0 };
    [_origVol * _drop] call acre_api_fnc_setGlobalVolume;
};
