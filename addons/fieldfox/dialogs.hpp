#define FF_H (0.96 * safezoneH)
#define FF_W (FF_H * (pixelW / pixelH))
#define FF_X (safezoneX + (safezoneW - FF_W) * 0.5)
#define FF_Y (safezoneY + (safezoneH - FF_H) * 0.5)

#define FF_PX(p) (FF_X + (p) * FF_W)
#define FF_PY(p) (FF_Y + (p) * FF_H)
#define FF_PW(p) ((p) * FF_W)
#define FF_PH(p) ((p) * FF_H)

class RscPicture;
class RscButton;

class FF_InvisibleButton : RscButton
{
    colorText[] = {0,0,0,0};
    colorDisabled[] = {0,0,0,0};
    colorBackground[] = {0,0,0,0};
    colorBackgroundDisabled[] = {0,0,0,0};
    colorBackgroundActive[] = {0,0,0,0};
    colorFocused[] = {0,0,0,0};
    tooltipColorText[] = {1,1,1,1};
    tooltipColorBox[] = {0,0,0,0.85};
    tooltipColorShade[] = {0,0,0,0.9};
    colorShadow[] = {0,0,0,0};
    colorBorder[] = {0,0,0,0};
    soundEnter[] = {"",0,1};
    soundPush[] = {"\A3\ui_f\data\sound\RscButton\soundPush",0.09,1};
    soundClick[] = {"",0,1};
    soundEscape[] = {"",0,1};
    text = "";
};

class RscDisplayFieldFox
{
    idd = 99180;
    movingEnable = 0;
    enableSimulation = 1;
    onLoad = "uiNamespace setVariable ['FF_Display', _this select 0]; uiNamespace setVariable ['FF_Dragging', false]; [] call FF_fnc_applyLayout;";
    onUnload = "uiNamespace setVariable ['FF_Display', displayNull]; uiNamespace setVariable ['FF_Dragging', false];";
    onMouseButtonDown = "['MOUSEDOWN', _this select 1] call FF_fnc_uiHandler;";
    onMouseMoving = "['MOUSEMOVE'] call FF_fnc_uiHandler;";
    onMouseButtonUp = "['MOUSEUP', _this select 1] call FF_fnc_uiHandler;";
    onKeyDown = "params ['_disp','_dik']; private _map = createHashMapFromArray [[2,'KP_1'],[3,'KP_2'],[4,'KP_3'],[5,'KP_4'],[6,'KP_5'],[7,'KP_6'],[8,'KP_7'],[9,'KP_8'],[10,'KP_9'],[11,'KP_0'],[52,'KP_DOT'],[12,'KP_SIGN'],[28,'ENTER'],[156,'ENTER'],[14,'BACK'],[200,'UP'],[208,'DOWN']]; private _btn = _map getOrDefault [_dik, '']; if (_btn != '') then { _btn call FF_fnc_uiHandler; true } else { false };";

    class ControlsBackground
    {
        class LcdScreen : RscPicture
        {
            idc = 101;
            x = FF_PX(0.32550);
            y = FF_PY(0.24400);
            w = FF_PW(0.38600);
            h = FF_PH(0.27450);
            text = "#(argb,1024,512,1)extension(""fieldfox"",""fieldfox_lcd"",1)";
        };

        class KnobImage : RscPicture
        {
            idc = 246;
            x = FF_PX(0.58641);
            y = FF_PY(0.59129);
            w = FF_PW(0.13382);
            h = FF_PH(0.13382);
            text = "\fieldfox\data\chassis_button.paa";
        };

        class ChassisImage : RscPicture
        {
            idc = 100;
            x = FF_X;
            y = FF_Y;
            w = FF_W;
            h = FF_H;
            text = "\fieldfox\data\chassis.paa";
        };
    };

    class Controls
    {
        // Softkeys F1 - F6
        class Btn_F1 : FF_InvisibleButton { idc = 201; x = FF_PX(0.33450); y = FF_PY(0.55500); w = FF_PW(0.04400); h = FF_PH(0.02750); tooltip = "Softkey 1 (F1)"; action = "'F1' call FF_fnc_uiHandler;"; };
        class Btn_F2 : FF_InvisibleButton { idc = 202; x = FF_PX(0.39900); y = FF_PY(0.55500); w = FF_PW(0.04400); h = FF_PH(0.02750); tooltip = "Softkey 2 (F2)"; action = "'F2' call FF_fnc_uiHandler;"; };
        class Btn_F3 : FF_InvisibleButton { idc = 203; x = FF_PX(0.46400); y = FF_PY(0.55500); w = FF_PW(0.04400); h = FF_PH(0.02750); tooltip = "Softkey 3 (F3)"; action = "'F3' call FF_fnc_uiHandler;"; };
        class Btn_F4 : FF_InvisibleButton { idc = 204; x = FF_PX(0.52900); y = FF_PY(0.55450); w = FF_PW(0.04400); h = FF_PH(0.02750); tooltip = "Softkey 4 (F4)"; action = "'F4' call FF_fnc_uiHandler;"; };
        class Btn_F5 : FF_InvisibleButton { idc = 205; x = FF_PX(0.59400); y = FF_PY(0.55450); w = FF_PW(0.04450); h = FF_PH(0.02750); tooltip = "Softkey 5 (F5)"; action = "'F5' call FF_fnc_uiHandler;"; };
        class Btn_F6 : FF_InvisibleButton { idc = 206; x = FF_PX(0.65850); y = FF_PY(0.55450); w = FF_PW(0.04450); h = FF_PH(0.02750); tooltip = "Softkey 6 (F6)"; action = "'F6' call FF_fnc_uiHandler;"; };

        // Left Column
        class Btn_Mode      : FF_InvisibleButton { idc = 210; x = FF_PX(0.33150); y = FF_PY(0.61500); w = FF_PW(0.04950); h = FF_PH(0.02700); tooltip = "Mode"; action = "'MODE' call FF_fnc_uiHandler;"; };
        class Btn_FreqDist  : FF_InvisibleButton { idc = 211; x = FF_PX(0.33050); y = FF_PY(0.64950); w = FF_PW(0.05200); h = FF_PH(0.02700); tooltip = "Freq / Dist"; action = "'FREQ_DIST' call FF_fnc_uiHandler;"; };
        class Btn_ScaleAmpt : FF_InvisibleButton { idc = 212; x = FF_PX(0.33000); y = FF_PY(0.68350); w = FF_PW(0.05250); h = FF_PH(0.02700); tooltip = "Scale / Amptd"; action = "'SCALE_AMPTD' call FF_fnc_uiHandler;"; };
        class Btn_Marker    : FF_InvisibleButton { idc = 213; x = FF_PX(0.33050); y = FF_PY(0.71800); w = FF_PW(0.05200); h = FF_PH(0.02650); tooltip = "Marker"; action = "'MARKER' call FF_fnc_uiHandler;"; };
        class Btn_MkrTools  : FF_InvisibleButton { idc = 214; x = FF_PX(0.33200); y = FF_PY(0.75200); w = FF_PW(0.04900); h = FF_PH(0.02650); tooltip = "Mkr -> / Tools"; action = "'MKR_TOOLS' call FF_fnc_uiHandler;"; };
        class Btn_Power     : FF_InvisibleButton { idc = 215; x = FF_PX(0.33050); y = FF_PY(0.78600); w = FF_PW(0.05200); h = FF_PH(0.03200); tooltip = "Power"; action = "'POWER' call FF_fnc_uiHandler;"; };

        // Center 3x4 Keypad
        class Btn_Measure   : FF_InvisibleButton { idc = 220; x = FF_PX(0.40950); y = FF_PY(0.61650); w = FF_PW(0.04550); h = FF_PH(0.04600); tooltip = "Measure / 1"; action = "'MEASURE' call FF_fnc_uiHandler;"; };
        class Btn_BW        : FF_InvisibleButton { idc = 221; x = FF_PX(0.47050); y = FF_PY(0.61550); w = FF_PW(0.04700); h = FF_PH(0.04650); tooltip = "BW / 2"; action = "'BW' call FF_fnc_uiHandler;"; };
        class Btn_Sweep     : FF_InvisibleButton { idc = 222; x = FF_PX(0.53250); y = FF_PY(0.61650); w = FF_PW(0.04600); h = FF_PH(0.04550); tooltip = "Sweep / 3"; action = "'SWEEP' call FF_fnc_uiHandler;"; };

        class Btn_MeasSetup : FF_InvisibleButton { idc = 223; x = FF_PX(0.40800); y = FF_PY(0.67000); w = FF_PW(0.04700); h = FF_PH(0.04600); tooltip = "Meas Setup / 4"; action = "'MEAS_SETUP' call FF_fnc_uiHandler;"; };
        class Btn_Cal       : FF_InvisibleButton { idc = 224; x = FF_PX(0.47050); y = FF_PY(0.67000); w = FF_PW(0.04700); h = FF_PH(0.04600); tooltip = "Cal / 5"; action = "'CAL' call FF_fnc_uiHandler;"; };
        class Btn_Trace     : FF_InvisibleButton { idc = 225; x = FF_PX(0.53250); y = FF_PY(0.66950); w = FF_PW(0.04700); h = FF_PH(0.04600); tooltip = "Trace / 6"; action = "'TRACE' call FF_fnc_uiHandler;"; };

        class Btn_System    : FF_InvisibleButton { idc = 226; x = FF_PX(0.40850); y = FF_PY(0.72400); w = FF_PW(0.04700); h = FF_PH(0.04600); tooltip = "System / 7"; action = "'SYSTEM' call FF_fnc_uiHandler;"; };
        class Btn_Limit     : FF_InvisibleButton { idc = 227; x = FF_PX(0.47050); y = FF_PY(0.72400); w = FF_PW(0.04650); h = FF_PH(0.04550); tooltip = "Limit / 8"; action = "'LIMIT' call FF_fnc_uiHandler;"; };
        class Btn_SaveRecall: FF_InvisibleButton { idc = 228; x = FF_PX(0.53250); y = FF_PY(0.72350); w = FF_PW(0.04650); h = FF_PH(0.04600); tooltip = "Save / Recall / 9"; action = "'SAVE_RECALL' call FF_fnc_uiHandler;"; };

        class Btn_Preset    : FF_InvisibleButton { idc = 229; x = FF_PX(0.41000); y = FF_PY(0.77800); w = FF_PW(0.04550); h = FF_PH(0.04450); tooltip = "Preset / ."; action = "'PRESET' call FF_fnc_uiHandler;"; };
        class Btn_Zero      : FF_InvisibleButton { idc = 230; x = FF_PX(0.47050); y = FF_PY(0.77750); w = FF_PW(0.04650); h = FF_PH(0.04550); tooltip = "0"; action = "'KP_0' call FF_fnc_uiHandler;"; };
        class Btn_RunHold   : FF_InvisibleButton { idc = 231; x = FF_PX(0.53250); y = FF_PY(0.77700); w = FF_PW(0.04500); h = FF_PH(0.04450); tooltip = "Run / Hold (+/-)"; action = "'RUN_HOLD' call FF_fnc_uiHandler;"; };

        // Right Navigation & Rotary Knob
        class Btn_RotaryKnob : FF_InvisibleButton
        {
            idc = 240;
            x = FF_PX(0.60950);
            y = FF_PY(0.61450);
            w = FF_PW(0.08800);
            h = FF_PH(0.08750);
            tooltip = "Rotary Knob (Scroll)";
            onMouseZChanged = "params ['_ctrl', '_dz']; if (_dz > 0) then { 'KNOB_CW' call FF_fnc_uiHandler; } else { 'KNOB_CCW' call FF_fnc_uiHandler; };";
        };
        class Btn_Up    : FF_InvisibleButton { idc = 241; x = FF_PX(0.59900); y = FF_PY(0.71500); w = FF_PW(0.04600); h = FF_PH(0.02850); tooltip = "Up"; action = "'UP' call FF_fnc_uiHandler;"; };
        class Btn_Down  : FF_InvisibleButton { idc = 242; x = FF_PX(0.59800); y = FF_PY(0.75150); w = FF_PW(0.04650); h = FF_PH(0.02800); tooltip = "Down"; action = "'DOWN' call FF_fnc_uiHandler;"; };
        class Btn_Enter : FF_InvisibleButton { idc = 243; x = FF_PX(0.65950); y = FF_PY(0.71500); w = FF_PW(0.04650); h = FF_PH(0.06400); tooltip = "Enter"; action = "'ENTER' call FF_fnc_uiHandler;"; };
        class Btn_Back  : FF_InvisibleButton { idc = 244; x = FF_PX(0.59900); y = FF_PY(0.78850); w = FF_PW(0.04500); h = FF_PH(0.02700); tooltip = "Back"; action = "'BACK' call FF_fnc_uiHandler;"; };
        class Btn_Esc   : FF_InvisibleButton { idc = 245; x = FF_PX(0.65950); y = FF_PY(0.78750); w = FF_PW(0.04500); h = FF_PH(0.02850); tooltip = "Esc"; action = "'ESC' call FF_fnc_uiHandler;"; };
    };
};

class RscTitles
{
    class RscFieldFoxDocked
    {
        idd = 99181;
        duration = 1e10;
        fadein = 0;
        fadeout = 0;
        movingEnable = 0;
        enableSimulation = 1;
        onLoad = "uiNamespace setVariable ['FF_DockedDisplay', _this select 0]; [] call FF_fnc_applyLayout;";
        onUnload = "uiNamespace setVariable ['FF_DockedDisplay', displayNull];";

        class Controls
        {
            class LcdScreen : RscPicture
            {
                idc = 101;
                x = FF_PX(0.32550);
                y = FF_PY(0.24400);
                w = FF_PW(0.38600);
                h = FF_PH(0.27450);
                text = "#(argb,1024,512,1)extension(""fieldfox"",""fieldfox_lcd"",1)";
            };

            class KnobImage : RscPicture
            {
                idc = 246;
                x = FF_PX(0.58641);
                y = FF_PY(0.59129);
                w = FF_PW(0.13382);
                h = FF_PH(0.13382);
                text = "\fieldfox\data\chassis_button.paa";
            };

            class ChassisImage : RscPicture
            {
                idc = 100;
                x = FF_X;
                y = FF_Y;
                w = FF_W;
                h = FF_H;
                text = "\fieldfox\data\chassis.paa";
            };
        };
    };
};
