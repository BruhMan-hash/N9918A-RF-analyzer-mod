private _disp = uiNamespace getVariable ["FF_Display", displayNull];
if (!isNull _disp) then {
    private _scale = (missionNamespace getVariable ["FF_setting_scale", 0.90]) max 0.20 min 2.0;
    private _h = _scale * safezoneH;
    private _w = _h * (pixelW / pixelH);

    private _defX = safezoneX + (safezoneW - _w) * 0.5;
    private _defY = safezoneY + (safezoneH - _h) * 0.5;
    private _pos = uiNamespace getVariable ["FF_CustomPos", [_defX, _defY]];

    private _minX = safezoneX - _w * 0.25;
    private _maxX = safezoneX + safezoneW - _w * 0.75;
    private _minY = safezoneY - _h * 0.10;
    private _maxY = safezoneY + safezoneH - _h * 0.85;
    private _baseX = ((_pos select 0) max _minX) min _maxX;
    private _baseY = ((_pos select 1) max _minY) min _maxY;

    uiNamespace setVariable ["FF_Bounds", [_baseX, _baseY, _w, _h]];

    private _layout = [
        [101, 0.32550, 0.24400, 0.38600, 0.27450],
        [246, 0.58641, 0.59129, 0.13382, 0.13382],
        [100, 0.00000, 0.00000, 1.00000, 1.00000],
        [201, 0.33450, 0.55500, 0.04400, 0.02750],
        [202, 0.39900, 0.55500, 0.04400, 0.02750],
        [203, 0.46400, 0.55500, 0.04400, 0.02750],
        [204, 0.52900, 0.55450, 0.04400, 0.02750],
        [205, 0.59400, 0.55450, 0.04450, 0.02750],
        [206, 0.65850, 0.55450, 0.04450, 0.02750],
        [210, 0.33150, 0.61500, 0.04950, 0.02700],
        [211, 0.33050, 0.64950, 0.05200, 0.02700],
        [212, 0.33000, 0.68350, 0.05250, 0.02700],
        [213, 0.33050, 0.71800, 0.05200, 0.02650],
        [214, 0.33200, 0.75200, 0.04900, 0.02650],
        [215, 0.33050, 0.78600, 0.05200, 0.03200],
        [220, 0.40950, 0.61650, 0.04550, 0.04600],
        [221, 0.47050, 0.61550, 0.04700, 0.04650],
        [222, 0.53250, 0.61650, 0.04600, 0.04550],
        [223, 0.40800, 0.67000, 0.04700, 0.04600],
        [224, 0.47050, 0.67000, 0.04700, 0.04600],
        [225, 0.53250, 0.66950, 0.04700, 0.04600],
        [226, 0.40850, 0.72400, 0.04700, 0.04600],
        [227, 0.47050, 0.72400, 0.04650, 0.04550],
        [228, 0.53250, 0.72350, 0.04650, 0.04600],
        [229, 0.41000, 0.77800, 0.04550, 0.04450],
        [230, 0.47050, 0.77750, 0.04650, 0.04550],
        [231, 0.53250, 0.77700, 0.04500, 0.04450],
        [240, 0.60950, 0.61450, 0.08800, 0.08750],
        [241, 0.59900, 0.71500, 0.04600, 0.02850],
        [242, 0.59800, 0.75150, 0.04650, 0.02800],
        [243, 0.65950, 0.71500, 0.04650, 0.06400],
        [244, 0.59900, 0.78850, 0.04500, 0.02700],
        [245, 0.65950, 0.78750, 0.04500, 0.02850]
    ];

    {
        _x params ["_idc", "_px", "_py", "_pw", "_ph"];
        private _ctrl = _disp displayCtrl _idc;
        if (!isNull _ctrl) then {
            _ctrl ctrlSetPosition [_baseX + _px * _w, _baseY + _py * _h, _pw * _w, _ph * _h];
            _ctrl ctrlCommit 0;
        };
    } forEach _layout;
};

private _dockDisp = uiNamespace getVariable ["FF_DockedDisplay", displayNull];
if (!isNull _dockDisp) then {
    private _dScale = (missionNamespace getVariable ["FF_setting_dockScale", 0.38]) max 0.10 min 1.25;
    private _dh = _dScale * safezoneH;
    private _dw = _dh * (pixelW / pixelH);
    private _corner = missionNamespace getVariable ["FF_setting_dockCorner", 1];
    private _pad = 0.012;

    private _dx = safezoneX + safezoneW - _dw + (_dw * 0.18) - _pad;
    private _dy = safezoneY + safezoneH - _dh + (_dh * 0.06) - _pad;
    switch (_corner) do {
        case 0: {
            _dx = safezoneX + safezoneW - _dw + (_dw * 0.18) - _pad;
            _dy = safezoneY - (_dh * 0.04) + _pad;
        };
        case 1: {
            _dx = safezoneX + safezoneW - _dw + (_dw * 0.18) - _pad;
            _dy = safezoneY + safezoneH - _dh + (_dh * 0.06) - _pad;
        };
        case 2: {
            _dx = safezoneX - (_dw * 0.18) + _pad;
            _dy = safezoneY + safezoneH - _dh + (_dh * 0.06) - _pad;
        };
        case 3: {
            _dx = safezoneX - (_dw * 0.18) + _pad;
            _dy = safezoneY - (_dh * 0.04) + _pad;
        };
    };

    private _lcd = _dockDisp displayCtrl 101;
    if (!isNull _lcd) then {
        _lcd ctrlSetPosition [_dx + 0.32550 * _dw, _dy + 0.24400 * _dh, 0.38600 * _dw, 0.27450 * _dh];
        _lcd ctrlCommit 0;
    };
    private _knobDock = _dockDisp displayCtrl 246;
    if (!isNull _knobDock) then {
        _knobDock ctrlSetPosition [_dx + 0.58641 * _dw, _dy + 0.59129 * _dh, 0.13382 * _dw, 0.13382 * _dh];
        _knobDock ctrlSetAngle [uiNamespace getVariable ["FF_KnobAngle", 0], 0.5, 0.5];
        _knobDock ctrlCommit 0;
    };
    private _chassis = _dockDisp displayCtrl 100;
    if (!isNull _chassis) then {
        _chassis ctrlSetPosition [_dx, _dy, _dw, _dh];
        _chassis ctrlCommit 0;
    };
};
