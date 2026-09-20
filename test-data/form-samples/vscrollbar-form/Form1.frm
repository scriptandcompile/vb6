VERSION 5.00
Begin VB.Form Form1
   Caption         =   "VScrollBar Samples"
   ClientHeight    =   10680
   ClientWidth     =   8000
   Begin VB.Label lblVsbLeftGroup
      Caption         =   "Vertical ScrollBar Styles:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.VScrollBar vsbDefault
      Height          =   3000
      Left            =   240
      Top             =   600
      Width           =   255
   End
   Begin VB.Label lblVsbDefault
      Caption         =   "Default VScrollBar: Vertical scroll bar with Min=0, Max=32767"
      Height          =   375
      Left            =   240
      Top             =   3660
      Width           =   4000
   End
   Begin VB.VScrollBar vsbFlat
      Appearance      =   0  'Flat
      Height          =   3000
      Left            =   240
      Top             =   4140
      Width           =   255
   End
   Begin VB.Label lblVsbFlat
      Caption         =   "Appearance=0 (Flat): Flat scroll bar without 3D effect"
      Height          =   375
      Left            =   240
      Top             =   7140
      Width           =   4000
   End
   Begin VB.VScrollBar vsbMax
      Height          =   3000
      Left            =   240
      Max             =   1000
      Top             =   7620
      Width           =   255
   End
   Begin VB.Label lblVsbMax
      Caption         =   "Max=1000: Maximum scroll value is 1000 (default Min=0)"
      Height          =   375
      Left            =   240
      Top             =   10620
      Width           =   4000
   End
   Begin VB.VScrollBar vsbMin
      Height          =   3000
      Left            =   240
      Min             =   -500
      Top             =   11100
      Width           =   255
   End
   Begin VB.Label lblVsbMin
      Caption         =   "Min=-500: Minimum scroll value is -500, range is -500 to 32767"
      Height          =   375
      Left            =   240
      Top             =   14100
      Width           =   4000
   End
   Begin VB.Label lblVsbRightGroup
      Caption         =   "Appearance Examples:"
      Height          =   375
      Left            =   6000
      Top             =   120
      Width           =   1800
   End
   Begin VB.VScrollBar vsbDisabled
      Enabled         =   0  'False
      Height          =   3000
      Left            =   6000
      Top             =   600
      Width           =   255
   End
   Begin VB.Label lblVsbDisabled
      Caption         =   "Enabled=False: Disabled (grayed out)"
      Height          =   375
      Left            =   6000
      Top             =   3660
      Width           =   1800
   End
   Begin VB.VScrollBar vsb3D
      Appearance      =   1  '3D
      Height          =   3000
      Left            =   6000
      Top             =   4140
      Width           =   255
   End
   Begin VB.Label lblVsb3D
      Caption         =   "Appearance=1 (3D): Standard 3D effect"
      Height          =   375
      Left            =   6000
      Top             =   7140
      Width           =   1800
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
