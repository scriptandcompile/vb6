VERSION 5.00
Begin VB.Form Form1
   Caption         =   "OptionButton Samples"
   ClientHeight    =   12120
   ClientWidth     =   9000
   Begin VB.OptionButton optDefault
      Caption         =   "Default OptionButton"
      Height          =   375
      Left            =   240
      Top             =   240
      Width           =   3000
   End
   Begin VB.Label lblOptDefault
      Caption         =   "Default OptionButton (Value=0, not selected)"
      Height          =   375
      Left            =   240
      Top             =   660
      Width           =   4000
   End
   Begin VB.OptionButton optSelected
      Caption         =   "Selected (Value=1)"
      Height          =   375
      Left            =   240
      Top             =   1140
      Value           =   1  'Selected
      Width           =   3000
   End
   Begin VB.Label lblOptSelected
      Caption         =   "Value=1 (Selected): Radio button is filled in"
      Height          =   375
      Left            =   240
      Top             =   1560
      Width           =   4000
   End
   Begin VB.OptionButton optFlat
      Appearance      =   0  'Flat
      Caption         =   "Flat Appearance"
      Height          =   375
      Left            =   240
      Top             =   2040
      Width           =   3000
   End
   Begin VB.Label lblOptFlat
      Caption         =   "Appearance=0 (Flat): Radio button appears flush"
      Height          =   375
      Left            =   240
      Top             =   2460
      Width           =   4000
   End
   Begin VB.OptionButton optBold
      Caption         =   "Bold Font"
      FontBold        =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   2940
      Width           =   3000
   End
   Begin VB.Label lblOptBold
      Caption         =   "FontBold=True (bold text)"
      Height          =   375
      Left            =   240
      Top             =   3360
      Width           =   4000
   End
   Begin VB.OptionButton optItalic
      Caption         =   "Italic Font"
      FontItalic      =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   3840
      Width           =   3000
   End
   Begin VB.Label lblOptItalic
      Caption         =   "FontItalic=True (italic text)"
      Height          =   375
      Left            =   240
      Top             =   4260
      Width           =   4000
   End
   Begin VB.OptionButton optUnderline
      Caption         =   "Underlined Font"
      FontUnderline   =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   4740
      Width           =   3000
   End
   Begin VB.Label lblOptUnderline
      Caption         =   "FontUnderline=True (underlined text)"
      Height          =   375
      Left            =   240
      Top             =   5160
      Width           =   4000
   End
   Begin VB.OptionButton optFontArial
      Caption         =   "Arial Font"
      FontName        =   "Arial"
      Height          =   375
      Left            =   240
      Top             =   5640
      Width           =   3000
   End
   Begin VB.Label lblOptFontArial
      Caption         =   "FontName=Arial"
      Height          =   375
      Left            =   240
      Top             =   6060
      Width           =   4000
   End
   Begin VB.OptionButton optRightAlign
      Alignment       =   1  'Right Justify
      Caption         =   "Right Aligned<< "
      Height          =   375
      Left            =   240
      Top             =   6540
      Width           =   3000
   End
   Begin VB.Label lblOptRightAlign
      Caption         =   "Alignment=1 (Right Justify): Radio button on right, text on left"
      Height          =   375
      Left            =   240
      Top             =   6960
      Width           =   4000
   End
   Begin VB.OptionButton optRedColor
      Caption         =   "Red ForeColor"
      ForeColor       =   &H0000FF&
      Height          =   375
      Left            =   240
      Top             =   7440
      Width           =   3000
   End
   Begin VB.Label lblOptRedColor
      Caption         =   "ForeColor=Red (255,0,0) for text and radio button"
      Height          =   375
      Left            =   240
      Top             =   7860
      Width           =   4000
   End
   Begin VB.OptionButton optCustomBackColor
      BackColor       =   &H8000000F&
      Caption         =   "Custom BackColor"
      Height          =   375
      Left            =   240
      Top             =   8340
      Width           =   3000
   End
   Begin VB.Label lblOptBackColor
      Caption         =   "Custom BackColor (background color)"
      Height          =   375
      Left            =   240
      Top             =   8760
      Width           =   4000
   End
   Begin VB.OptionButton optDisabled
      Caption         =   "Disabled"
      Enabled         =   0  'False
      Height          =   375
      Left            =   240
      Top             =   9240
      Width           =   3000
   End
   Begin VB.Label lblOptDisabled
      Caption         =   "Enabled=False (disabled, grayed out)"
      Height          =   375
      Left            =   240
      Top             =   9660
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
