if (!hasInterface) exitWith {};

// Battery drain tracking
private _nowTick = diag_tickTime;
private _lastTick = uiNamespace getVariable ["FF_LastScanTime", _nowTick];
private _dtMin = ((_nowTick - _lastTick) max 0.0 min 5.0) / 60.0;
uiNamespace setVariable ["FF_LastScanTime", _nowTick];

private _drainRate = missionNamespace getVariable ["FF_setting_batteryDrain", 0.4];
private _bat = uiNamespace getVariable ["FF_BatteryPct", 100.0];
if (_bat > 0 && { _drainRate > 0 }) then {
    _bat = (_bat - (_drainRate * _dtMin)) max 0.0;
    uiNamespace setVariable ["FF_BatteryPct", _bat];
    if (_bat <= 0) then {
        "fieldfox" callExtension ["set_power", [false]];
        hint "FieldFox battery depleted.";
    };
};

// Connected vehicle / static DUT test cable update (CAT / NA / VVM modes)
private _dutTarget = uiNamespace getVariable ["FF_DUT_Target", objNull];
if (!isNull _dutTarget) then {
    if (!alive _dutTarget || { (_dutTarget distance player) > 12 }) then {
        uiNamespace setVariable ["FF_DUT_Target", objNull];
        hint "FieldFox RF Test Cable disconnected (out of range).";
    } else {
        private _hullDmg = (_dutTarget getHitPointDamage "HitHull") max (damage _dutTarget);
        private _baseDmg = _dutTarget getVariable ["FF_RF_BaseDmg", 0.0];
        private _dmgHp = (1.0 - ((_hullDmg - _baseDmg) max 0.0)) max 0.0 min 1.0;
        private _varHp = _dutTarget getVariable ["FF_RF_Health", _dmgHp];
        private _hp = _varHp min _dmgHp;
        private _cLen = _dutTarget getVariable ["FF_RF_CableLen", 3.5];
        private _plotMax = 3.85;
        private _fDist = ((_dutTarget getVariable ["FF_RF_FaultDist", _cLen * 0.6]) min _plotMax) max 0.45;
        private _mastDist = (_cLen min _plotMax) max 0.85;
        private _name = getText (configFile >> "CfgVehicles" >> (typeOf _dutTarget) >> "displayName");
        if (_name == "") then { _name = typeOf _dutTarget; };

        private _baseRl = -28.0 + ((1.0 - _hp) * 20.0);
        private _resDepth = -26.0 + ((1.0 - _hp) * 21.0);
        private _faultsStr = "";
        if (_hp < 0.85 && { _hp >= 0.55 }) then {
            _faultsStr = format ["%1,%2,Loose Conn", ((_cLen * 0.25) min 1.2) toFixed 2, (-14.0 + (0.85 - _hp) * 18.0) toFixed 1];
        } else {
            if (_hp < 0.55 && { _hp >= 0.25 }) then {
                _faultsStr = format ["%1,%2,Kinked Coax", _fDist toFixed 2, (-9.0 + (0.55 - _hp) * 12.0) toFixed 1];
            } else {
                if (_hp < 0.25) then {
                    _faultsStr = format ["%1,%2,Severed Mast", _mastDist toFixed 2, (-1.8) toFixed 1];
                };
            };
        };
        "fieldfox" callExtension ["set_dut", [_name, 0.22, 0.69, _baseRl, 150.0, _resDepth, _faultsStr]];
    };
};

private _playerPos = getPosASL player;
private _playerEye = eyePos player;
private _lookVec = getCameraViewDirection player;
private _lookAz = (_lookVec select 0) atan2 (_lookVec select 1);
if (_lookAz < 0) then { _lookAz = _lookAz + 360; };

private _dirActive = missionNamespace getVariable ["FF_dirAntennaActive", false];

private _entries = [];
private _rainVal = rain;
private _tfarRangeCoef = (missionNamespace getVariable ["TFAR_globalRadioRangeCoef", 1.0]) max 0.1;

private _computeRxDbm = {
    params ["_txPosASL", "_freqMHz", "_txPowerDbm", ["_isLocalSelf", false]];
    private _distM = (_playerPos vectorDistance _txPosASL) max 1.0;
    private _fspl = (20 * (log _distM)) + (20 * (log (_freqMHz max 1.0))) - 27.55;

    private _hDiff = abs ((_txPosASL select 2) - (_playerPos select 2));
    private _heightBonus = ((_hDiff / 30.0) min 4.0) max 0.0;

    private _rainLoss = 0;
    if (_rainVal > 0.05 && { _freqMHz > 1000 }) then {
        _rainLoss = _rainVal * (_distM / 1000.0) * (((_freqMHz / 1000.0) min 26.5) * 0.18);
    };

    private _losLoss = 0;
    if (!_isLocalSelf) then {
        if (terrainIntersectASL [_playerEye, _txPosASL vectorAdd [0,0,1.5]]) then {
            _losLoss = _losLoss + 24;
        };
        if (lineIntersects [_playerEye, _txPosASL vectorAdd [0,0,1.5], player]) then {
            _losLoss = _losLoss + 8;
        };
    };

    private _antGain = 0;
    if (_dirActive && { !_isLocalSelf } && { _distM > 2.0 }) then {
        private _dx = (_txPosASL select 0) - (_playerPos select 0);
        private _dy = (_txPosASL select 1) - (_playerPos select 1);
        private _txAz = _dx atan2 _dy;
        if (_txAz < 0) then { _txAz = _txAz + 360; };
        private _angDiff = abs (_txAz - _lookAz);
        if (_angDiff > 180) then { _angDiff = 360 - _angDiff; };
        private _lobe = (cos _angDiff) * 0.5 + 0.5;
        _antGain = -13.0 + (22.0 * (_lobe ^ 2.2));
    };

    (_txPowerDbm - _fspl - _losLoss - _rainLoss + _heightBonus + _antGain)
};

private _hasTFAR = isClass (configFile >> "CfgPatches" >> "tfar_core") || { !isNil "TFAR_fnc_getSwFrequency" };
private _hasACRE = isClass (configFile >> "CfgPatches" >> "acre_main") || { !isNil "acre_api_fnc_getCurrentRadioList" };

private _scanUnits = (allPlayers + (vehicles select { count crew _x > 0 })) select { (_x distance player) < (15000 * _tfarRangeCoef) };
if !(player in _scanUnits) then { _scanUnits pushBack player; };

{
    private _unit = _x;
    private _pos = getPosASL _unit;
    private _isSelf = (_unit == player);

    // Apply vehicle RF antenna mismatch loss when unit transmits from a damaged vehicle
    private _vehLossDb = 0;
    private _veh = vehicle _unit;
    if (_veh != _unit) then {
        private _vHp = _veh getVariable ["FF_RF_Health", 1.0];
        if (_vHp < 0.85) then {
            _vehLossDb = (1.0 - (_vHp / 0.85)) * 18.0;
        };
    };

    if (_hasTFAR) then {
        private _txData = _unit getVariable ["FF_TFAR_TxData", nil];
        if (!isNil "_txData") then {
            _txData params [["_freqMHz", 0], ["_pwrDbm", 37], ["_tag", "TFAR_FM"]];
            if (_freqMHz > 0) then {
                private _adjPwr = _pwrDbm + (20 * (log _tfarRangeCoef)) - _vehLossDb;
                private _rx = [_pos, _freqMHz, _adjPwr, _isSelf] call _computeRxDbm;
                _entries pushBack format ["%1,%2,0.025,%3", _freqMHz, _rx, _tag];
            };
        } else {
            if (_isSelf) then {
                if (missionNamespace getVariable ["TF_tangent_sw_pressed", false]) then {
                    private _swRadio = call TFAR_fnc_activeSwRadio;
                    if (!isNil "_swRadio" && { !(_swRadio isEqualTo "") }) then {
                        private _freqStr = _swRadio call TFAR_fnc_getSwFrequency;
                        private _swFreq = if (_freqStr isEqualType "") then { parseNumber _freqStr } else { _freqStr };
                        if (_swFreq > 0) then {
                            private _rx = [_pos, _swFreq, 37 - _vehLossDb, true] call _computeRxDbm;
                            _entries pushBack format ["%1,%2,0.025,TFAR_SW", _swFreq, _rx];
                        };
                    };
                };
                if (missionNamespace getVariable ["TF_tangent_lr_pressed", false]) then {
                    private _lrRadio = call TFAR_fnc_activeLrRadio;
                    if (!isNil "_lrRadio" && { !(_lrRadio isEqualTo []) }) then {
                        private _freqStr = _lrRadio call TFAR_fnc_getLrFrequency;
                        private _lrFreq = if (_freqStr isEqualType "") then { parseNumber _freqStr } else { _freqStr };
                        if (_lrFreq > 0) then {
                            private _rx = [_pos, _lrFreq, 43 - _vehLossDb, true] call _computeRxDbm;
                            _entries pushBack format ["%1,%2,0.025,TFAR_LR", _lrFreq, _rx];
                        };
                    };
                };
            };
        };
    };

    if (_hasACRE && { _unit getVariable ["acre_sys_core_isTransmitting", false] }) then {
        private _acreFreq = _unit getVariable ["FF_ACRE_TxFreq", 0];
        private _acrePwr = _unit getVariable ["FF_ACRE_TxPower", 37];

        if (_acreFreq <= 0 && { _isSelf } && { !isNil "acre_api_fnc_getCurrentRadio" } && { !isNil "acre_api_fnc_getRadioChannel" }) then {
            private _radioId = call acre_api_fnc_getCurrentRadio;
            if (!isNil "_radioId" && { !(_radioId isEqualTo "") }) then {
                private _ch = [_radioId] call acre_api_fnc_getRadioChannel;
                if (!isNil "acre_api_fnc_getPresetChannelField") then {
                    private _preset = "default";
                    if (!isNil "acre_api_fnc_getPreset") then {
                        _preset = [_radioId] call acre_api_fnc_getPreset;
                    };
                    private _baseType = _radioId;
                    if (!isNil "acre_api_fnc_getBaseRadio") then {
                        _baseType = [_radioId] call acre_api_fnc_getBaseRadio;
                    };
                    private _fVal = [_baseType, _preset, _ch, "frequencyTX"] call acre_api_fnc_getPresetChannelField;
                    if (!isNil "_fVal" && { _fVal isEqualType 0 } && { _fVal > 0 }) then {
                        _acreFreq = _fVal;
                    };
                    private _bUpper = toUpper _baseType;
                    _acrePwr = switch (true) do {
                        case ("343" in _bUpper): { 27 };
                        case ("117F" in _bUpper): { 43 };
                        case ("148" in _bUpper): { 37 };
                        case ("152" in _bUpper): { 37 };
                        case ("77" in _bUpper): { 36 };
                        case ("SEM52" in _bUpper): { 33 };
                        default { 37 };
                    };
                };
            };
        };

        if (_acreFreq <= 0) then { _acreFreq = 52.0; };
        private _rx = [_pos, _acreFreq, _acrePwr - _vehLossDb, _isSelf] call _computeRxDbm;
        _entries pushBack format ["%1,%2,0.025,ACRE2", _acreFreq, _rx];
    };
} forEach _scanUnits;

private _maxRange = missionNamespace getVariable ["FF_setting_scanRange", 30000];
private _ewObjects = allMissionObjects "All" select {
    !isNil { _x getVariable "FF_EW_Emitter" } && { (_x distance player) < _maxRange }
};

{
    private _data = _x getVariable "FF_EW_Emitter";
    _data params [
        ["_freqMHz", 2400, [0]],
        ["_avgDbm", 40, [0]],
        ["_bwMHz", 5, [0]],
        ["_emitterType", "EW_JAMMER", [""]],
        ["_peakDbm", nil],
        ["_minDbm", nil]
    ];
    private _pPeak = if (isNil "_peakDbm") then { _avgDbm } else { _peakDbm max _avgDbm };
    private _pMin  = if (isNil "_minDbm")  then { _avgDbm } else { _minDbm min _avgDbm };
    private _txDbm = _avgDbm;
    if (_pPeak > _pMin) then {
        private _t = diag_tickTime;
        private _eUpper = toUpper _emitterType;
        if ("RADAR" in _eUpper || { "PULSE" in _eUpper }) then {
            private _ph = (_t * 1.4) % 1.0;
            _txDbm = if (_ph < 0.22) then { _pPeak } else { _pMin };
        } else {
            if ("FHSS" in _eUpper || { "HOP" in _eUpper }) then {
                _txDbm = _pMin + random (_pPeak - _pMin);
            } else {
                // Non-predictable organic random walk around _avgDbm clamped to [_pMin, _pPeak]
                private _prev = _x getVariable ["FF_EW_CurDbm", _avgDbm];
                private _span = (_pPeak - _pMin) max 0.01;
                private _pull = (_avgDbm - _prev) * 0.25;
                private _jitter = (random 1.0 + random 1.0 - 1.0) * (_span * 0.45);
                _txDbm = (_prev + _pull + _jitter) max _pMin min _pPeak;
                _x setVariable ["FF_EW_CurDbm", _txDbm];
            };
        };
    };
    private _rx = [getPosASL _x, _freqMHz, _txDbm, false] call _computeRxDbm;
    _entries pushBack format ["%1,%2,%3,%4", _freqMHz, _rx, _bwMHz, _emitterType];
} forEach _ewObjects;

private _ambientOffset = missionNamespace getVariable ["FF_setting_ambientNoise", 0];
private _weatherNoise = (_rainVal * 3.5) + ((overcast - 0.5) max 0.0) * 2.0;
private _noiseFloor = -103.5 + _ambientOffset + _weatherNoise + (random 2.0 - 1.0);

private _d = date;
private _hr = _d select 3;
private _mn = _d select 4;
private _ampm = ["AM", "PM"] select (_hr >= 12);
private _hr12 = if (_hr == 0) then { 12 } else { if (_hr > 12) then { _hr - 12 } else { _hr } };
private _clockStr = format [
    "%1-%2-%3 %4:%5 %6",
    _d select 0,
    [_d select 1, 2] call CBA_fnc_formatNumber,
    [_d select 2, 2] call CBA_fnc_formatNumber,
    _hr12,
    [_mn, 2] call CBA_fnc_formatNumber,
    _ampm
];

"fieldfox" callExtension ["set_gps", [mapGridPosition player]];
"fieldfox" callExtension ["set_env", [_clockStr, round _bat, _noiseFloor]];
"fieldfox" callExtension ["update_rf", [_entries joinString ";"]];
