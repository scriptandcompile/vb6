VERSION 5.00
Begin VB.Form Form1
   Caption         =   "CheckBox Samples"
   ClientHeight    =   12360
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
   Begin VB.CheckBox chkChecked
      Caption         =   "Checked"
      Height          =   375
      Left            =   240
      Top             =   1140
      Value           =   1  'Checked
      Width           =   3000
   End
   Begin VB.Label lblChkChecked
      Caption         =   "Value=1 (Checked): Box is checked/on"
      Height          =   375
      Left            =   240
      Top             =   1560
      Width           =   4000
   End
   Begin VB.CheckBox chkGrayed
      Caption         =   "Grayed"
      Height          =   375
      Left            =   240
      Top             =   2040
      Value           =   2  'Grayed
      Width           =   3000
   End
   Begin VB.Label lblChkGrayed
      Caption         =   "Value=2 (Grayed): Indeterminate state (tri-state)"
      Height          =   375
      Left            =   240
      Top             =   2460
      Width           =   4000
   End
   Begin VB.CheckBox chkFlat
      Appearance      =   0  'Flat
      Caption         =   "Flat Appearance"
      Height          =   375
      Left            =   240
      Top             =   2940
      Width           =   3000
   End
   Begin VB.Label lblChkFlat
      Caption         =   "Appearance=0 (Flat): Checkbox appears flush with form"
      Height          =   375
      Left            =   240
      Top             =   3360
      Width           =   4000
   End
   Begin VB.CheckBox chkBold
      Caption         =   "Bold Font"
      FontBold        =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   3840
      Width           =   3000
   End
   Begin VB.Label lblChkBold
      Caption         =   "FontBold=True (bold text)"
      Height          =   375
      Left            =   240
      Top             =   4260
      Width           =   4000
   End
   Begin VB.CheckBox chkItalic
      Caption         =   "Italic Font"
      FontItalic      =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   4740
      Width           =   3000
   End
   Begin VB.Label lblChkItalic
      Caption         =   "FontItalic=True (italic text)"
      Height          =   375
      Left            =   240
      Top             =   5160
      Width           =   4000
   End
   Begin VB.CheckBox chkUnderline
      Caption         =   "Underlined Font"
      FontUnderline   =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   5640
      Width           =   3000
   End
   Begin VB.Label lblChkUnderline
      Caption         =   "FontUnderline=True (underlined text)"
      Height          =   375
      Left            =   240
      Top             =   6060
      Width           =   4000
   End
   Begin VB.CheckBox chkFontArial
      Caption         =   "Arial Font"
      FontName        =   "Arial"
      Height          =   375
      Left            =   240
      Top             =   6540
      Width           =   3000
   End
   Begin VB.Label lblChkFontArial
      Caption         =   "FontName=Arial"
      Height          =   375
      Left            =   240
      Top             =   6960
      Width           =   4000
   End
   Begin VB.CheckBox chkRightAlign
      Alignment       =   1  'Right Justify
      Caption         =   "Right Aligned<<"
      Height          =   375
      Left            =   240
      Top             =   7440
      Width           =   3000
   End
   Begin VB.Label lblChkRightAlign
      Caption         =   "Alignment=1 (Right Justify): Checkbox on left, text on right"
      Height          =   375
      Left            =   240
      Top             =   7860
      Width           =   4000
   End
   Begin VB.CheckBox chkRedColor
      Caption         =   "Red ForeColor"
      ForeColor       =   &H0000FF&
      Height          =   375
      Left            =   240
      Top             =   8340
      Width           =   3000
   End
   Begin VB.Label lblChkRedColor
      Caption         =   "ForeColor=Red (255,0,0) for text and checkbox"
      Height          =   375
      Left            =   240
      Top             =   8760
      Width           =   4000
   End
   Begin VB.CheckBox chkCustomBackColor
      BackColor       =   &H8000000F&
      Caption         =   "Custom BackColor"
      Height          =   375
      Left            =   240
      Top             =   9240
      Width           =   3000
   End
   Begin VB.Label lblChkBackColor
      Caption         =   "Custom BackColor (background color)"
      Height          =   375
      Left            =   240
      Top             =   9660
      Width           =   4000
   End
   Begin VB.CheckBox chkDisabled
      Caption         =   "Disabled"
      Enabled         =   0  'False
      Height          =   375
      Left            =   240
      Top             =   10140
      Width           =   3000
   End
   Begin VB.Label lblChkDisabled
      Caption         =   "Enabled=False (disabled, grayed out)"
      Height          =   375
      Left            =   240
      Top             =   10560
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
