VERSION 5.00
Begin VB.Form Form1
   Caption         =   "Image Samples"
   ClientHeight    =   10920
   ClientWidth     =   9000
   Begin VB.Label lblImgLeftGroup
      Caption         =   "Image Control Styles:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.Image imgDefault
      Height          =   615
      Left            =   240
      Top             =   600
      Width           =   615
   End
   Begin VB.Label lblImgDefault
      Caption         =   "Default Image: Standard appearance with border"
      Height          =   375
      Left            =   240
      Top             =   1260
      Width           =   4000
   End
   Begin VB.Image imgFlat
      Appearance      =   0  'Flat
      Height          =   615
      Left            =   240
      Top             =   1740
      Width           =   615
   End
   Begin VB.Label lblImgFlat
      Caption         =   "Appearance=0 (Flat): Flat border style"
      Height          =   375
      Left            =   240
      Top             =   2400
      Width           =   4000
   End
   Begin VB.Image imgBorderFixed
      BorderStyle     =   1  'Fixed Single
      Height          =   615
      Left            =   240
      Top             =   2880
      Width           =   615
   End
   Begin VB.Label lblImgBorderFixed
      Caption         =   "BorderStyle=1 (Fixed Single): Thin single-pixel border"
      Height          =   375
      Left            =   240
      Top             =   3540
      Width           =   4000
   End
   Begin VB.Image imgStretch
      Stretch         =   -1  'True
      Height          =   615
      Left            =   240
      Top             =   4020
      Width           =   615
   End
   Begin VB.Label lblImgStretch
      Caption         =   "Stretch=True: Image stretches/squashes to fit control size"
      Height          =   375
      Left            =   240
      Top             =   4680
      Width           =   4000
   End
   Begin VB.Image imgNoStretch
      Stretch         =   0  'False
      Height          =   615
      Left            =   240
      Top             =   5160
      Width           =   615
   End
   Begin VB.Label lblImgNoStretch
      Caption         =   "Stretch=False: Image keeps original aspect ratio, may not fill control"
      Height          =   375
      Left            =   240
      Top             =   5820
      Width           =   4000
   End
   Begin VB.Image img3D
      Appearance      =   1  '3D
      Height          =   615
      Left            =   240
      Top             =   6300
      Width           =   615
   End
   Begin VB.Label lblImg3D
      Caption         =   "Appearance=1 (3D): Button-like 3D border effect"
      Height          =   375
      Left            =   240
      Top             =   6960
      Width           =   4000
   End
   Begin VB.Image imgBorderNone
      BorderStyle     =   0  'None
      Height          =   615
      Left            =   240
      Top             =   7440
      Width           =   615
   End
   Begin VB.Label lblImgBorderNone
      Caption         =   "BorderStyle=0 (None): No visible border at all"
      Height          =   375
      Left            =   240
      Top             =   8100
      Width           =   4000
   End
   Begin VB.Label lblImgRightGroup
      Caption         =   "Style Combinations:"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   4000
   End
   Begin VB.Image imgFlatNoStretch
      Appearance      =   0  'Flat
      BorderStyle     =   1  'Fixed Single
      Stretch         =   0  'False
      Height          =   615
      Left            =   4800
      Top             =   600
      Width           =   615
   End
   Begin VB.Label lblImgFlatNoStretch
      Caption         =   "Flat + Fixed Single Border + No Stretch"
      Height          =   375
      Left            =   4800
      Top             =   1260
      Width           =   4000
   End
   Begin VB.Image img3DStretch
      Appearance      =   1  '3D
      BorderStyle     =   0  'None
      Stretch         =   -1  'True
      Height          =   615
      Left            =   4800
      Top             =   1740
      Width           =   615
   End
   Begin VB.Label lblImg3DStretch
      Caption         =   "3D + No Border + Stretch=True"
      Height          =   375
      Left            =   4800
      Top             =   2400
      Width           =   4000
   End
   Begin VB.Image imgFlatStretch
      Appearance      =   0  'Flat
      BorderStyle     =   0  'None
      Stretch         =   -1  'True
      Height          =   615
      Left            =   4800
      Top             =   2880
      Width           =   615
   End
   Begin VB.Label lblImgFlatStretch
      Caption         =   "Flat + No Border + Stretch=True"
      Height          =   375
      Left            =   4800
      Top             =   3540
      Width           =   4000
   End
   Begin VB.Image imgDefaultBorderNone
      BorderStyle     =   0  'None
      Height          =   615
      Left            =   4800
      Top             =   4020
      Width           =   615
   End
   Begin VB.Label lblImgDefaultBorderNone
      Caption         =   "Default + No Border: Standard appearance without border"
      Height          =   375
      Left            =   4800
      Top             =   4680
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
