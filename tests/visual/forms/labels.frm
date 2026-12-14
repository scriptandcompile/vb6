VERSION 5.00
Begin VB.Form labels 
   Caption         =   "Label Matrix"
   ClientHeight    =   7400
   ClientWidth     =   12300
   ScaleHeight     =   7400
   ScaleWidth      =   12300
   Begin VB.Label lblRed 
      Caption         =   "vbRed foreground"
      ForeColor       =   &HFF&
      Left            =   150
      Top             =   150
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblGreen 
      Caption         =   "vbGreen foreground"
      ForeColor       =   &HFF00&
      Left            =   150
      Top             =   590
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblBlue 
      Caption         =   "vbBlue foreground"
      ForeColor       =   &HFF0000&
      Left            =   150
      Top             =   1030
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblYellowOnNavy 
      Caption         =   "Yellow on opaque navy"
      ForeColor       =   &HFFFF&
      BackColor       =   &H800000&
      Left            =   150
      Top             =   1470
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblTransparent 
      Caption         =   "Transparent backstyle (BackColor ignored)"
      ForeColor       =   &H0&
      BackColor       =   &HFF0000&
      BackStyle       =   0
      Left            =   150
      Top             =   1910
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblSerif 
      Caption         =   "Times New Roman serif"
      FontName        =   "Times New Roman"
      Left            =   150
      Top             =   2350
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblMono 
      Caption         =   "Courier New monospace"
      FontName        =   "Courier New"
      Left            =   150
      Top             =   2790
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblSans 
      Caption         =   "Verdana sans-serif"
      FontName        =   "Verdana"
      Left            =   150
      Top             =   3230
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblTwelve 
      Caption         =   "Twelve point text"
      FontSize        =   12
      Left            =   150
      Top             =   3670
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblTwenty 
      Caption         =   "Twenty point text"
      FontSize        =   20
      Left            =   150
      Top             =   4110
      Width           =   5850
      Height          =   400
   End
   Begin VB.Label lblBold 
      Caption         =   "Bold weight"
      FontBold        =   -1
      Left            =   150
      Top             =   4620
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblItalic 
      Caption         =   "Italic slant"
      FontItalic      =   -1
      Left            =   150
      Top             =   5060
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblUnderline 
      Caption         =   "Underlined text"
      FontUnderline   =   -1
      Left            =   150
      Top             =   5500
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblStrike 
      Caption         =   "Struck-through text"
      BeginProperty Font 
         Name            =   "MS Sans Serif"
         Size            =   8
         Charset         =   0
         Weight          =   400
         Underline       =   0
         Italic          =   0
         Strikethrough   =   -1
      EndProperty 
      Left            =   150
      Top             =   5940
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblCombinedStyle 
      Caption         =   "Bold italic underline"
      FontName        =   "Arial"
      FontBold        =   -1
      FontItalic      =   -1
      FontUnderline   =   -1
      Left            =   150
      Top             =   6380
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblRight 
      Caption         =   "Right-aligned text"
      Alignment       =   1
      Left            =   150
      Top             =   6820
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblCenter 
      Caption         =   "Center-aligned text"
      Alignment       =   2
      Left            =   6300
      Top             =   150
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblWrap 
      Caption         =   "WordWrap on: this caption is deliberately long so the label wraps across several lines inside its narrow box"
      WordWrap        =   -1
      Left            =   6300
      Top             =   590
      Width           =   2850
      Height          =   1240
   End
   Begin VB.Label lblDisabled 
      Caption         =   "Disabled label"
      Enabled         =   0
      Left            =   6300
      Top             =   1910
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblDisabledRed 
      Caption         =   "Disabled still keeps red ink"
      ForeColor       =   &HFF&
      Enabled         =   0
      Left            =   6300
      Top             =   2350
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblHidden 
      Caption         =   "Invisible label"
      Visible         =   0
      Left            =   6300
      Top             =   2790
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblBorder 
      Caption         =   "FixedSingle border"
      BorderStyle     =   1
      Left            =   6300
      Top             =   3230
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblFlat 
      Caption         =   "Flat appearance"
      Appearance      =   0
      Left            =   6300
      Top             =   3670
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblTooltip 
      Caption         =   "Hover me for a tooltip"
      ToolTipText     =   "A label tooltip"
      Left            =   6300
      Top             =   4110
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblMnemonic 
      Caption         =   "Save &File"
      Left            =   6300
      Top             =   4550
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblRtl 
      Caption         =   "Right-to-left direction"
      RightToLeft     =   -1
      Left            =   6300
      Top             =   4990
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblUnicode 
      Caption         =   "Café — naïve über: é ü ñ accents and an em dash"
      Left            =   6300
      Top             =   5430
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblBigRed 
      Caption         =   "24 point bold red"
      ForeColor       =   &HFF&
      FontName        =   "Arial"
      FontSize        =   24
      FontBold        =   -1
      Left            =   6300
      Top             =   5870
      Width           =   5850
      Height          =   500
   End
   Begin VB.Label lblWhiteOpaque 
      Caption         =   "White opaque block with border"
      BackColor       =   &HFFFFFF&
      BorderStyle     =   1
      Left            =   6300
      Top             =   6310
      Width           =   5850
      Height          =   300
   End
   Begin VB.Label lblDefault 
      Caption         =   "Plain default label"
      Left            =   6300
      Top             =   6750
      Width           =   5850
      Height          =   300
   End
End
