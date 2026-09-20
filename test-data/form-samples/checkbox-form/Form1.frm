VERSION 5.00
Begin VB.Form Form1
   Caption         =   "CheckBox Samples"
   ClientHeight    =   13200
   ClientWidth     =   9000
   Begin VB.CheckBox chkDefault
      Caption         =   "Default CheckBox"
      Height          =   375
      Left            =   240
      Top             =   240
      Width           =   3000
    End
    Begin VB.Label lblChkDefault
       Caption         =   "Default CheckBox (Value=0, unchecked)"
       Height          =   375
       Left            =   240
       Top             =   660
       Width           =   4000
    End
    Begin VB.CheckBox chkLeftJustify
       Alignment       =   0  'Left Justify
       Caption         =   "LeftJustify Checkbox"
       Height          =   375
       Left            =   240
       Top             =   1080
       Width           =   3000
    End
    Begin VB.Label lblChkLeftJustify
       Caption         =   "Alignment=0 (Left Justify): checkbox box on left, text on right - aligned left."
       Height          =   375
       Left            =   240
       Top             =   1500
       Width           =   4500
    End
    Begin VB.CheckBox chkChecked
       Caption         =   "Checked"
       Height          =   375
       Left            =   240
       Top             =   1920
       Value           =   1  'Checked
       Width           =   3000
    End
    Begin VB.Label lblChkChecked
       Caption         =   "Value=1 (Checked): Box is checked/on"
       Height          =   375
       Left            =   240
       Top             =   2340
       Width           =   4000
    End
    Begin VB.CheckBox chkGrayed
       Caption         =   "Grayed"
       Height          =   375
       Left            =   240
       Top             =   2760
       Value           =   2  'Grayed
       Width           =   3000
    End
    Begin VB.Label lblChkGrayed
       Caption         =   "Value=2 (Grayed): Indeterminate state (tri-state)"
       Height          =   375
       Left            =   240
       Top             =   3180
       Width           =   4000
    End
    Begin VB.CheckBox chkFlat
       Appearance      =   0  'Flat
       Caption         =   "Flat Appearance"
       Height          =   375
       Left            =   240
       Top             =   3600
       Width           =   3000
    End
    Begin VB.Label lblChkFlat
       Caption         =   "Appearance=0 (Flat): Checkbox appears flush with form"
       Height          =   375
       Left            =   240
       Top             =   4020
       Width           =   4000
    End
    Begin VB.CheckBox chkBold
       Caption         =   "Bold Font"
       FontBold        =   -1  'True
       Height          =   375
       Left            =   240
       Top             =   4440
       Width           =   3000
    End
    Begin VB.Label lblChkBold
       Caption         =   "FontBold=True (bold text)"
       Height          =   375
       Left            =   240
       Top             =   4860
       Width           =   4000
    End
    Begin VB.CheckBox chkItalic
       Caption         =   "Italic Font"
       FontItalic      =   -1  'True
       Height          =   375
       Left            =   240
       Top             =   5520
       Width           =   3000
    End
    Begin VB.Label lblChkItalic
       Caption         =   "FontItalic=True (italic text)"
       Height          =   375
       Left            =   240
       Top             =   5940
       Width           =   4000
    End
    Begin VB.CheckBox chkUnderline
       Caption         =   "Underlined Font"
       FontUnderline   =   -1  'True
       Height          =   375
       Left            =   240
       Top             =   6420
       Width           =   3000
    End
    Begin VB.Label lblChkUnderline
       Caption         =   "FontUnderline=True (underlined text)"
       Height          =   375
       Left            =   240
       Top             =   6840
       Width           =   4000
    End
    Begin VB.CheckBox chkFontArial
       Caption         =   "Arial Font"
       FontName        =   "Arial"
       Height          =   375
       Left            =   240
       Top             =   7320
       Width           =   3000
    End
    Begin VB.Label lblChkFontArial
       Caption         =   "FontName=Arial"
       Height          =   375
       Left            =   240
       Top             =   7740
       Width           =   4000
    End
    Begin VB.CheckBox chkRightAlign
       Alignment       =   1  'Right Justify
       Caption         =   "Right Aligned<<"
       Height          =   375
       Left            =   240
       Top             =   8220
       Width           =   3000
    End
    Begin VB.Label lblChkRightAlign
       Caption         =   "Alignment=1 (Right Justify): text on left, aligned to the left. Checkbox on right, aligned to the right."
       Height          =   375
       Left            =   240
       Top             =   8640
       Width           =   4000
    End
    Begin VB.CheckBox chkRedColor
       Caption         =   "Red ForeColor"
       ForeColor       =   &H0000FF&
       Height          =   375
       Left            =   240
       Top             =   9120
       Width           =   3000
    End
    Begin VB.Label lblChkRedColor
       Caption         =   "ForeColor=Red (255,0,0) for text and checkbox"
       Height          =   375
       Left            =   240
       Top             =   9540
       Width           =   4000
    End
    Begin VB.CheckBox chkCustomBackColor
       BackColor       =   &H8000000F&
       Caption         =   "Custom BackColor"
       Height          =   375
       Left            =   240
       Top             =   10020
       Width           =   3000
    End
    Begin VB.Label lblChkBackColor
       Caption         =   "Custom BackColor (background color)"
       Height          =   375
       Left            =   240
       Top             =   10440
       Width           =   4000
    End
    Begin VB.CheckBox chkDisabled
       Caption         =   "Disabled"
       Enabled         =   0  'False
       Height          =   375
       Left            =   240
       Top             =   10920
       Width           =   3000
    End
    Begin VB.Label lblChkDisabled
       Caption         =   "Enabled=False (disabled, grayed out)"
       Height          =   375
       Left            =   240
       Top             =   11340
       Width           =   4000
    End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
