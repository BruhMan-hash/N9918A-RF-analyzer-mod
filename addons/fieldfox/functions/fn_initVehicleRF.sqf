params [["_veh", objNull, [objNull]]];
if (isNull _veh || !alive _veh) exitWith {};
if (!local _veh) exitWith {};

if (isNil { _veh getVariable "FF_RF_CableLen" }) then {
    private _bb = boundingBoxReal _veh;
    private _len = (((_bb select 1) select 1) - ((_bb select 0) select 1)) max 2.5 min 18.0;
    private _cableLen = (_len * 0.55) max 2.5 min 9.0;
    _veh setVariable ["FF_RF_CableLen", _cableLen, true];
};

if (isNil { _veh getVariable "FF_RF_Health" }) then {
    private _hullDmg = (_veh getHitPointDamage "HitHull") max (damage _veh);
    private _hp = (1.0 - _hullDmg) max 0.0 min 1.0;
    _veh setVariable ["FF_RF_Health", _hp, true];
    _veh setVariable ["FF_RF_BaseDmg", _hullDmg, true];
};

if (isNil { _veh getVariable "FF_RF_FaultDist" }) then {
    private _cLen = _veh getVariable ["FF_RF_CableLen", 3.5];
    _veh setVariable ["FF_RF_FaultDist", ((_cLen * (0.35 + random 0.45)) min 3.6) max 0.6, true];
};

if (!(_veh getVariable ["FF_RF_EHAdded", false])) then {
    _veh setVariable ["FF_RF_EHAdded", true];
    private _updateFromDamage = {
        params ["_unit"];
        if (!local _unit) exitWith {};
        private _hullDmg = (_unit getHitPointDamage "HitHull") max (damage _unit);
        private _baseDmg = _unit getVariable ["FF_RF_BaseDmg", 0.0];
        private _extraDmg = (_hullDmg - _baseDmg) max 0.0;
        private _next = (1.0 - _extraDmg) max 0.0 min 1.0;
        private _cur = _unit getVariable ["FF_RF_Health", 1.0];
        if (_next < _cur) then {
            _unit setVariable ["FF_RF_Health", _next, true];
            private _mult = if (_next >= 0.85) then {
                1.0
            } else {
                (0.08 + (_next / 0.85) * 0.92) max 0.08 min 1.0
            };
            _unit setVariable ["tf_sendingDistanceMultiplicator", _mult, true];
        };
    };
    _veh addEventHandler ["Dammaged", { [_this select 0] call _updateFromDamage; }];
    _veh addEventHandler ["Hit", {
        params ["_unit", "_source", "_damage"];
        if (!local _unit) exitWith {};
        if (_damage > 0.04) then {
            private _cur = _unit getVariable ["FF_RF_Health", 1.0];
            private _next = (_cur - (_damage * 0.55)) max 0.0;
            _unit setVariable ["FF_RF_Health", _next, true];
            private _mult = if (_next >= 0.85) then {
                1.0
            } else {
                (0.08 + (_next / 0.85) * 0.92) max 0.08 min 1.0
            };
            _unit setVariable ["tf_sendingDistanceMultiplicator", _mult, true];
        };
        [_unit] call _updateFromDamage;
    }];
};
