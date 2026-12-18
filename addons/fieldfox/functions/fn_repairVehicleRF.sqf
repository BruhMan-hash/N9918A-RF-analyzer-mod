params [["_target", objNull, [objNull]], ["_player", objNull, [objNull]]];
if (isNull _target) exitWith {};

private _curDmg = (_target getHitPointDamage "HitHull") max (damage _target);
_target setVariable ["FF_RF_BaseDmg", _curDmg, true];
_target setVariable ["FF_RF_Health", 1.0, true];
_target setVariable ["tf_sendingDistanceMultiplicator", 1.0, true];

if (hasInterface && { _player == player }) then {
    hint "RF antenna and coax repaired (VSWR nominal).";
};
