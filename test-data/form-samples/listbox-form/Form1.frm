VERSION 5.00
Begin VB.Form Form1
   Caption         =   "ListBox Samples"
   ClientHeight    =   12360
   ClientWidth     =   9000
   Begin VB.Label lblLstLeftGroup
      Caption         =   "ListBox Styles and Properties:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.ListBox lstDefault
      Height          =   1600
      Left            =   240
      Top             =   600
      Width           =   3000
   End
   Begin VB.Label lblLstDefault
      Caption         =   "Default ListBox: Multi-select list with standard 3D border"
      Height          =   375
      Left            =   240
      Top             =   2280
      Width           =   4000
   End
   Begin VB.ListBox lstFlat
      Appearance      =   0  'Flat
      Height          =   1600
      Left            =   240
      Top             =   2760
      Width           =   3000
   End
   Begin VB.Label lblLstFlat
      Caption         =   "Appearance=0 (Flat): No 3D border effect"
      Height          =   375
      Left            =   240
      Top             =   4440
      Width           =   4000
   End
   Begin VB.ListBox lstBold
      FontBold        =   -1  'True
      Height          =   1600
      Left            =   240
      Top             =   4920
      Width           =   3000
   End
   Begin VB.Label lblLstBold
      Caption         =   "FontBold=True: All list items displayed in bold"
      Height          =   375
      Left            =   240
      Top             =   6600
      Width           =   4000
   End
   Begin VB.ListBox lstItalic
      FontItalic      =   -1  'True
      Height          =   1600
      Left            =   240
      Top             =   7080
      Width           =   3000
   End
   Begin VB.Label lblLstItalic
      Caption         =   "FontItalic=True: All list items displayed in italic"
      Height          =   375
      Left            =   240
      Top             =   8760
      Width           =   4000
   End
   Begin VB.Label lblLstRightGroup
      Caption         =   "Font and Color Options:"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   4000
   End
   Begin VB.ListBox lstFontArial
      FontName        =   "Arial"
      Height          =   1600
      Left            =   4800
      Top             =   600
      Width           =   3800
   End
   Begin VB.Label lblLstFontArial
      Caption         =   "FontName=Arial: All items use Arial font"
      Height          =   375
      Left            =   4800
      Top             =   2280
      Width           =   4000
   End
   Begin VB.ListBox lstRedColor
      ForeColor       =   &H0000FF&
      Height          =   1600
      Left            =   4800
      Top             =   2760
      Width           =   3800
   End
   Begin VB.Label lblLstRedColor
      Caption         =   "ForeColor=Red (255,0,0): All text displayed in red"
      Height          =   375
      Left            =   4800
      Top             =   4440
      Width           =   4000
   End
   Begin VB.ListBox lstYellowBack
      BackColor       =   &HFFFF&
      Height          =   1600
      Left            =   4800
      Top             =   4920
      Width           =   3800
   End
   Begin VB.Label lblLstYellowBack
      Caption         =   "BackColor=Yellow (255,255,0): Yellow background"
      Height          =   375
      Left            =   4800
      Top             =   6600
      Width           =   4000
   End
   Begin VB.ListBox lstDisabled
      Enabled         =   0  'False
      Height          =   1600
      Left            =   4800
      Top             =   7080
      Width           =   3800
   End
   Begin VB.Label lblLstDisabled
      Caption         =   "Enabled=False: ListBox is grayed out and not selectable"
      Height          =   375
      Left            =   4800
      Top             =   8760
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
