VERSION 5.00
Begin VB.Form Form1
   Caption         =   "HScrollBar Samples"
   ClientHeight    =   10680
   ClientWidth     =   9000
   Begin VB.HScrollBar hsbDefault
      Height          =   255
      Left            =   240
      Top             =   240
      Width           =   4000
   End
   Begin VB.Label lblHsbDefault
      Caption         =   "Default HScrollBar: Horizontal scroll bar with Min=0, Max=32767"
      Height          =   375
      Left            =   240
      Top             =   540
      Width           =   4000
   End
   Begin VB.HScrollBar hsbFlat
      Appearance      =   0  'Flat
      Height          =   255
      Left            =   240
      Top             =   1020
      Width           =   4000
   End
   Begin VB.Label lblHsbFlat
      Caption         =   "Appearance=0 (Flat): Flat scroll bar without 3D effect"
      Height          =   375
      Left            =   240
      Top             =   1320
      Width           =   4000
   End
   Begin VB.HScrollBar hsbMax
      Height          =   255
      Left            =   240
      Max             =   1000
      Top             =   1800
      Width           =   4000
   End
   Begin VB.Label lblHsbMax
      Caption         =   "Max=1000: Maximum scroll value is 1000 (default Min=0)"
      Height          =   375
      Left            =   240
      Top             =   2100
      Width           =   4000
   End
   Begin VB.HScrollBar hsbMin
      Height          =   255
      Left            =   240
      Min             =   -500
      Top             =   2580
      Width           =   4000
   End
   Begin VB.Label lblHsbMin
      Caption         =   "Min=-500: Minimum scroll value is -500, range is -500 to 32767"
      Height          =   375
      Left            =   240
      Top             =   2880
      Width           =   4000
   End
   Begin VB.HScrollBar hsbSmallChange
      Height          =   255
      Left            =   240
      SmallChange     =   50
      Top             =   3360
      Width           =   4000
   End
   Begin VB.Label lblHsbSmallChange
      Caption         =   "SmallChange=50: Arrow buttons scroll by 50 units each click"
      Height          =   375
      Left            =   240
      Top             =   3660
      Width           =   4000
   End
   Begin VB.HScrollBar hsbLargeChange
      Height          =   255
      Left            =   240
      LargeChange     =   100
      Top             =   4140
      Width           =   4000
   End
   Begin VB.Label lblHsbLargeChange
      Caption         =   "LargeChange=100: Thumb area clicks scroll by 100 units"
      Height          =   375
      Left            =   240
      Top             =   4440
      Width           =   4000
   End
   Begin VB.HScrollBar hsbDisabled
      Enabled         =   0  'False
      Height          =   255
      Left            =   240
      Top             =   4920
      Width           =   4000
   End
   Begin VB.Label lblHsbDisabled
      Caption         =   "Enabled=False: Scroll bar is grayed out and not interactive"
      Height          =   375
      Left            =   240
      Top             =   5220
      Width           =   4000
   End
   Begin VB.HScrollBar hsb3D
      Appearance      =   1  '3D
      Height          =   255
      Left            =   240
      Top             =   5700
      Width           =   4000
   End
   Begin VB.Label lblHsb3D
      Caption         =   "Appearance=1 (3D): Standard 3D scroll bar (default)"
      Height          =   375
      Left            =   240
      Top             =   6000
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
