VERSION 5.00
Begin VB.Form Form1
   Caption         =   "CommandButton Samples"
   ClientHeight    =   11760
   ClientWidth     =   9000
   Begin VB.Label lblBtnStandardGroup
      Caption         =   "Standard Button Styles (3D Appearance):"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.CommandButton cmdDefault
      Caption         =   "Default Button"
      Height          =   495
      Left            =   240
      Top             =   600
      Width           =   2000
   End
   Begin VB.Label lblBtnDefault
      Caption         =   "Default Property=False (normal button)"
      Height          =   375
      Left            =   240
      Top             =   1152
      Width           =   4000
   End
   Begin VB.CommandButton cmdDefaultTrue
      Caption         =   "Default=True"
      Default         =   -1  'True
      Height          =   495
      Left            =   240
      Top             =   1632
      Width           =   2000
   End
   Begin VB.Label lblBtnDefaultTrue
      Caption         =   "Default Property=True (appears raised, activated on Enter)"
      Height          =   375
      Left            =   240
      Top             =   2184
      Width           =   4000
   End
   Begin VB.CommandButton cmdCancel
      Caption         =   "Cancel=True"
      Cancel          =   -1  'True
      Height          =   495
      Left            =   240
      Top             =   2664
      Width           =   2000
   End
   Begin VB.Label lblBtnCancel
      Caption         =   "Cancel Property=True (activated on Escape key)"
      Height          =   375
      Left            =   240
      Top             =   3216
      Width           =   4000
   End
   Begin VB.CommandButton cmdStandard
      Caption         =   "Style=Standard (3D)"
      Height          =   495
      Left            =   240
      Style           =   0  'Standard
      Top             =   3696
      Width           =   2000
   End
   Begin VB.Label lblBtnStandard
      Caption         =   "Style=0 (Standard): Uses system appearance, ignores BackColor"
      Height          =   375
      Left            =   240
      Top             =   4248
      Width           =   4000
   End
   Begin VB.Label lblBtnGraphicalGroup
      Caption         =   "Graphical Button Styles (custom colors):"
      Height          =   375
      Left            =   240
      Top             =   4800
      Width           =   4000
   End
   Begin VB.CommandButton cmdGraphical
      Caption         =   "Style=Graphical"
      Height          =   495
      Left            =   240
      Style           =   1  'Graphical
      Top             =   5280
      Width           =   2000
   End
   Begin VB.Label lblBtnGraphical
      Caption         =   "Style=1 (Graphical): Allows custom BackColor and ForeColor"
      Height          =   375
      Left            =   240
      Top             =   5832
      Width           =   4000
   End
   Begin VB.CommandButton cmdFlat
      Caption         =   "Appearance: Flat"
      Height          =   495
      Left            =   240
      Appearance      =   0  'Flat
      Top             =   6312
      Width           =   2000
   End
   Begin VB.Label lblBtnFlat
      Caption         =   "Appearance=0 (Flat): Button appears flush with the form"
      Height          =   375
      Left            =   240
      Top             =   6864
      Width           =   4000
   End
   Begin VB.CommandButton cmdDisabled
      Caption         =   "Disabled"
      Enabled         =   0  'False
      Height          =   495
      Left            =   240
      Top             =   7344
      Width           =   2000
   End
   Begin VB.Label lblBtnDisabled
      Caption         =   "Enabled=False (button is grayed out and not clickable)"
      Height          =   375
      Left            =   240
      Top             =   7896
      Width           =   4000
   End
   Begin VB.Label lblBtnFontGroup
      Caption         =   "Font Styles:"
      Height          =   375
      Left            =   240
      Top             =   8400
      Width           =   4000
   End
   Begin VB.CommandButton cmdFontArial
      Caption         =   "Arial Bold"
      FontBold        =   -1  'True
      FontName        =   "Arial"
      Height          =   495
      Left            =   240
      Top             =   8880
      Width           =   2000
   End
   Begin VB.Label lblBtnFontArial
      Caption         =   "FontName=Arial, FontBold=True"
      Height          =   375
      Left            =   240
      Top             =   9432
      Width           =   4000
   End
   Begin VB.CommandButton cmdFontTimes
      Caption         =   "Times New Roman"
      FontName        =   "Times New Roman"
      Height          =   495
      Left            =   240
      Top             =   9840
      Width           =   2000
   End
   Begin VB.Label lblBtnFontTimes
      Caption         =   "FontName=Times New Roman"
      Height          =   375
      Left            =   240
      Top             =   10392
      Width           =   4000
   End
   Begin VB.CommandButton cmdFontItalic
      Caption         =   "Italic Font"
      FontItalic      =   -1  'True
      Height          =   495
      Left            =   240
      Top             =   10800
      Width           =   2000
   End
   Begin VB.Label lblBtnFontItalic
      Caption         =   "FontItalic=True (italic text)"
      Height          =   375
      Left            =   240
      Top             =   11352
      Width           =   4000
   End
   Begin VB.CommandButton cmdFontUnderline
      Caption         =   "Underlined Font"
      FontUnderline   =   -1  'True
      Height          =   495
      Left            =   240
      Top             =   11760
      Width           =   2000
   End
   Begin VB.Label lblBtnFontUnderline
      Caption         =   "FontUnderline=True (underlined text)"
      Height          =   375
      Left            =   240
      Top             =   12312
      Width           =   4000
   End
   Begin VB.CommandButton cmdRightToLeft
      Caption         =   "RightToLeft"
      Height          =   495
      Left            =   240
      RightToLeft     =   1  'Right to Left Reading Order
      Top             =   12720
      Width           =   2000
   End
   Begin VB.Label lblBtnRTL
      Caption         =   "RightToLeft=True (right-to-left reading order)"
      Height          =   375
      Left            =   240
      Top             =   13272
      Width           =   4000
   End
   Begin VB.Label lblBtnGraphicGroup
      Caption         =   "Graphical Color Styles (Style=1 required for BackColor):"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   4000
   End
   Begin VB.CommandButton cmdGraphicRed
      BackColor       =   &H000000FF&
      Caption         =   "Graphical Red"
      Height          =   495
      Left            =   4800
      Style           =   1  'Graphical
      Top             =   600
      Width           =   2000
   End
   Begin VB.Label lblBtnGraphicRed
      Caption         =   "Graphical with BackColor=Red (requires Style=1)"
      Height          =   375
      Left            =   4800
      Top             =   1152
      Width           =   4000
   End
   Begin VB.CommandButton cmdGraphicGreen
      BackColor       =   &H00FF00&
      Caption         =   "Graphical Green"
      Height          =   495
      Left            =   4800
      Style           =   1  'Graphical
      Top             =   1632
      Width           =   2000
   End
   Begin VB.Label lblBtnGraphicGreen
      Caption         =   "Graphical with BackColor=Green"
      Height          =   375
      Left            =   4800
      Top             =   2184
      Width           =   4000
   End
   Begin VB.CommandButton cmdGraphicBlue
      BackColor       =   &HFF0000&
      Caption         =   "Graphical Blue"
      Height          =   495
      Left            =   4800
      Style           =   1  'Graphical
      Top             =   2664
      Width           =   2000
   End
   Begin VB.Label lblBtnGraphicBlue
      Caption         =   "Graphical with BackColor=Blue"
      Height          =   375
      Left            =   4800
      Top             =   3216
      Width           =   4000
   End
   Begin VB.CommandButton cmdCaptionAmpersand
      Caption         =   "&OK (mnemonic)"
      Height          =   495
      Left            =   4800
      Top             =   3696
      Width           =   2000
   End
   Begin VB.Label lblBtnMnemonic
      Caption         =   "Caption with & mnemonic (press Alt+O to activate)"
      Height          =   375
      Left            =   4800
      Top             =   4248
      Width           =   4000
   End
   Begin VB.CommandButton cmdTransparentOnGraphical
      BackColor       =   &H80000005&
      Caption         =   "Transparent on Graphical"
      Height          =   495
      Left            =   4800
      Style           =   1  'Graphical
      Top             =   4728
      Width           =   2000
   End
   Begin VB.Label lblBtnTransparent
      Caption         =   "BackColor=&H80000005 on Graphical: Uses system color (transparent look)"
      Height          =   375
      Left            =   4800
      Top             =   5280
      Width           =   4000
   End
   Begin VB.CommandButton cmdLargeButton
      Caption         =   "Larger Button"
      Height          =   735
      Left            =   4800
      Top             =   5760
      Width           =   2000
   End
   Begin VB.Label lblBtnLarge
      Caption         =   "Custom Height/Width: Buttons can be resized to any size"
      Height          =   375
      Left            =   4800
      Top             =   6540
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
