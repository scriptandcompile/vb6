VERSION 5.00
Begin VB.Form Form1
   Caption         =   "Label Samples"
   ClientHeight    =   12720
   ClientWidth     =   9000
   Begin VB.Label lblLeftGroup
      Caption         =   "BackStyle Options:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.Label lblTransparentDefault
      Caption         =   "Transparent + Default Font"
      Height          =   375
      Left            =   240
      Top             =   600
      Width           =   4000
   End
   Begin VB.Label lblTransparentDefaultDesc
      Caption         =   "BackStyle=0 (Transparent): Text appears directly on form background"
      Height          =   375
      Left            =   240
      Top             =   1020
      Width           =   4000
   End
   Begin VB.Label lblTransparentBold
      Caption         =   "Transparent + Bold Font"
      FontBold        =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   1500
      Width           =   4000
   End
   Begin VB.Label lblTransparentBoldDesc
      Caption         =   "Transparent background with bold text"
      Height          =   375
      Left            =   240
      Top             =   1920
      Width           =   4000
   End
   Begin VB.Label lblTransparentItalic
      Caption         =   "Transparent + Italic Font"
      FontItalic      =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   2400
      Width           =   4000
   End
   Begin VB.Label lblTransparentItalicDesc
      Caption         =   "Transparent background with italic text"
      Height          =   375
      Left            =   240
      Top             =   2820
      Width           =   4000
   End
   Begin VB.Label lblTransparentUnderline
      Caption         =   "Transparent + Underline"
      FontUnderline   =   -1  'True
      Height          =   375
      Left            =   240
      Top             =   3300
      Width           =   4000
   End
   Begin VB.Label lblTransparentUnderlineDesc
      Caption         =   "Transparent background with underlined text"
      Height          =   375
      Left            =   240
      Top             =   3720
      Width           =   4000
   End
   Begin VB.Label lblOpaqueWhite
      BackStyle       =   1  'Opaque
      Caption         =   "Opaque White Background"
      Height          =   375
      Left            =   240
      Top             =   4200
      Width           =   4000
   End
   Begin VB.Label lblOpaqueWhiteDesc
      Caption         =   "BackStyle=1 (Opaque) with white background blocks form behind it"
      Height          =   375
      Left            =   240
      Top             =   4620
      Width           =   4000
   End
   Begin VB.Label lblOpaqueBlue
      BackColor       =   &HFF&
      BackStyle       =   1  'Opaque
      Caption         =   "Opaque Blue Background"
      Height          =   375
      Left            =   240
      Top             =   5100
      Width           =   4000
   End
   Begin VB.Label lblOpaqueBlueDesc
      Caption         =   "BackStyle=1 (Opaque) with blue background"
      Height          =   375
      Left            =   240
      Top             =   5520
      Width           =   4000
   End
   Begin VB.Label lblOpaqueRed
      BackColor       =   &HFF00&
      BackStyle       =   1  'Opaque
      Caption         =   "Opaque Red Background"
      Height          =   375
      Left            =   240
      Top             =   6000
      Width           =   4000
   End
   Begin VB.Label lblOpaqueRedDesc
      Caption         =   "BackStyle=1 (Opaque) with red background"
      Height          =   375
      Left            =   240
      Top             =   6420
      Width           =   4000
   End
   Begin VB.Label lblFontGroup
      Caption         =   "Font Styles:"
      Height          =   375
      Left            =   240
      Top             =   6900
      Width           =   4000
   End
   Begin VB.Label lblFontArial
      Caption         =   "Arial Font Bold"
      FontBold        =   -1  'True
      FontName        =   "Arial"
      Height          =   375
      Left            =   240
      Top             =   7380
      Width           =   4000
   End
   Begin VB.Label lblFontArialDesc
      Caption         =   "FontName=Arial, FontBold=True"
      Height          =   375
      Left            =   240
      Top             =   7800
      Width           =   4000
   End
   Begin VB.Label lblFontTimes
      Caption         =   "Times New Roman Font"
      FontName        =   "Times New Roman"
      Height          =   375
      Left            =   240
      Top             =   8280
      Width           =   4000
   End
   Begin VB.Label lblFontTimesDesc
      Caption         =   "FontName=Times New Roman"
      Height          =   375
      Left            =   240
      Top             =   8700
      Width           =   4000
   End
   Begin VB.Label lblFontCourier
      Caption         =   "Courier New Font"
      FontName        =   "Courier New"
      Height          =   375
      Left            =   240
      Top             =   9180
      Width           =   4000
   End
   Begin VB.Label lblFontCourierDesc
      Caption         =   "FontName=Courier New (monospace font)"
      Height          =   375
      Left            =   240
      Top             =   9600
      Width           =   4000
   End
   Begin VB.Label lblAlignGroup
      Caption         =   "Alignment Options:"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   3800
   End
   Begin VB.Label lblAlignmentLeft
      Alignment       =   0  'Left Justify
      Caption         =   "Left Justify >>>>"
      Height          =   375
      Left            =   4800
      Top             =   600
      Width           =   3800
   End
   Begin VB.Label lblAlignmentLeftDesc
      Caption         =   "Alignment=0 (Left Justify): Text starts at left edge"
      Height          =   375
      Left            =   4800
      Top             =   1020
      Width           =   3800
   End
   Begin VB.Label lblAlignmentCenter
      Alignment       =   1  'Center
      Caption         =   "Center"
      Height          =   375
      Left            =   4800
      Top             =   1500
      Width           =   3800
   End
   Begin VB.Label lblAlignmentCenterDesc
      Caption         =   "Alignment=1 (Center): Text centered in label bounds"
      Height          =   375
      Left            =   4800
      Top             =   1920
      Width           =   3800
   End
   Begin VB.Label lblAlignmentRight
      Alignment       =   2  'Right Justify
      Caption         =   ">>>> Right Justify"
      Height          =   375
      Left            =   4800
      Top             =   2400
      Width           =   3800
   End
   Begin VB.Label lblAlignmentRightDesc
      Caption         =   "Alignment=2 (Right Justify): Text aligned to right edge"
      Height          =   375
      Left            =   4800
      Top             =   2820
      Width           =   3800
   End
   Begin VB.Label lblWordWrapOn
      Caption         =   "WordWrap=True: This is a longer piece of text that should wrap to the next line when the label is narrow enough to demonstrate wrapping behavior."
      Height          =   615
      Left            =   4800
      Top             =   3300
      WordWrap        =   -1  'True
      Width           =   3000
   End
   Begin VB.Label lblWordWrapOnDesc
      Caption         =   "WordWrap=True: Text wraps to multiple lines within label width"
      Height          =   375
      Left            =   4800
      Top             =   3960
      Width           =   3800
   End
   Begin VB.Label lblWordWrapOff
      Caption         =   "WordWrap=False: This is a longer piece of text that will NOT wrap and may overflow the label bounds."
      Height          =   375
      Left            =   4800
      Top             =   4440
      WordWrap        =   0  'False
      Width           =   3000
   End
   Begin VB.Label lblWordWrapOffDesc
      Caption         =   "WordWrap=False: Text does not wrap, may extend beyond label width"
      Height          =   375
      Left            =   4800
      Top             =   4860
      Width           =   3800
   End
   Begin VB.Label lblBorderStyleGroup
      Caption         =   "BorderStyle Options:"
      Height          =   375
      Left            =   4800
      Top             =   5340
      Width           =   3800
   End
   Begin VB.Label lblBorderStyleFixed
      BorderStyle     =   1  'Fixed Single
      Caption         =   "BorderStyle: Fixed Single"
      Height          =   375
      Left            =   4800
      Top             =   5820
      Width           =   3800
   End
   Begin VB.Label lblBorderStyleFixedDesc
      Caption         =   "BorderStyle=1 (Fixed Single): Border with single-pixel line"
      Height          =   375
      Left            =   4800
      Top             =   6240
      Width           =   3800
   End
   Begin VB.Label lblBorderStyleNone
      BorderStyle     =   0  'None
      Caption         =   "BorderStyle: None"
      Height          =   375
      Left            =   4800
      Top             =   6720
      Width           =   3800
   End
   Begin VB.Label lblBorderStyleNoneDesc
      Caption         =   "BorderStyle=0 (None): No border line around label"
      Height          =   375
      Left            =   4800
      Top             =   7140
      Width           =   3800
   End
   Begin VB.Label lblForeColorGroup
      Caption         =   "ForeColor Options:"
      Height          =   375
      Left            =   4800
      Top             =   7620
      Width           =   3800
   End
   Begin VB.Label lblForeColorRed
      Caption         =   "ForeColor: Red (255,0,0)"
      ForeColor       =   &H0000FF&
      Height          =   375
      Left            =   4800
      Top             =   8100
      Width           =   3800
   End
   Begin VB.Label lblForeColorRedDesc
      Caption         =   "ForeColor=Red (255,0,0)"
      Height          =   375
      Left            =   4800
      Top             =   8520
      Width           =   3800
   End
   Begin VB.Label lblForeColorBlue
      Caption         =   "ForeColor: Blue (0,0,255)"
      ForeColor       =   &HFF0000&
      Height          =   375
      Left            =   4800
      Top             =   9000
      Width           =   3800
   End
   Begin VB.Label lblForeColorBlueDesc
      Caption         =   "ForeColor=Blue (0,0,255)"
      Height          =   375
      Left            =   4800
      Top             =   9420
      Width           =   3800
   End
   Begin VB.Label lblForeColorGreen
      Caption         =   "ForeColor: Green (0,128,0)"
      ForeColor       =   &H008000&
      Height          =   375
      Left            =   4800
      Top             =   9900
      Width           =   3800
   End
   Begin VB.Label lblForeColorGreenDesc
      Caption         =   "ForeColor=Green (0,128,0)"
      Height          =   375
      Left            =   4800
      Top             =   10320
      Width           =   3800
   End
   Begin VB.Label lblAppearanceGroup
      Caption         =   "Appearance Options:"
      Height          =   375
      Left            =   4800
      Top             =   10800
      Width           =   3800
   End
   Begin VB.Label lblAppearance3D
      Appearance      =   1  '3D
      Caption         =   "Appearance: 3D (Default)"
      Height          =   375
      Left            =   4800
      Top             =   11280
      Width           =   3800
   End
   Begin VB.Label lblAppearance3DDesc
      Caption         =   "Appearance=1 (3D): Default 3D effect (default)"
      Height          =   375
      Left            =   4800
      Top             =   11700
      Width           =   3800
   End
   Begin VB.Label lblAppearanceFlat
      Appearance      =   0  'Flat
      Caption         =   "Appearance: Flat"
      Height          =   375
      Left            =   4800
      Top             =   12180
      Width           =   3800
   End
   Begin VB.Label lblAppearanceFlatDesc
      Caption         =   "Appearance=0 (Flat): Flat 2D appearance"
      Height          =   375
      Left            =   4800
      Top             =   12600
      Width           =   3800
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
