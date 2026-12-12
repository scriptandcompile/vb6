VERSION 5.00
Begin VB.Form Form1
   Caption         =   "ComboBox Samples"
   ClientHeight    =   12720
   ClientWidth     =   9000
   Begin VB.Label lblCboStyleGroup
      Caption         =   "ComboBox Styles:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.ComboBox cboDefault
      Height          =   315
      Left            =   240
      Style           =   0  'Dropdown
      Top             =   600
      Width           =   3000
   End
   Begin VB.Label lblCboDropdown
      Caption         =   "Style=0 (Dropdown): User can type or select from dropdown list"
      Height          =   375
      Left            =   240
      Top             =   960
      Width           =   4000
   End
   Begin VB.ComboBox cboDropdownSimple
      Height          =   315
      Left            =   240
      Style           =   1  'Dropdown Simple
      Top             =   1440
      Width           =   3000
   End
   Begin VB.Label lblCboDropdownSimple
      Caption         =   "Style=1 (Dropdown Simple): List always visible, user can type"
      Height          =   375
      Left            =   240
      Top             =   1800
      Width           =   4000
   End
   Begin VB.ComboBox cboDropdownList
      Height          =   315
      Left            =   240
      Style           =   2  'Dropdown List
      Top             =   2280
      Width           =   3000
   End
   Begin VB.Label lblCboDropdownList
      Caption         =   "Style=2 (Dropdown List): User can only select, cannot type"
      Height          =   375
      Left            =   240
      Top             =   2640
      Width           =   4000
   End
   Begin VB.Label lblCboFontGroup
      Caption         =   "Font Styles:"
      Height          =   375
      Left            =   240
      Top             =   3120
      Width           =   4000
   End
   Begin VB.ComboBox cboFlat
      Appearance      =   0  'Flat
      Height          =   315
      Left            =   240
      Top             =   3600
      Width           =   3000
   End
   Begin VB.Label lblCboFlat
      Caption         =   "Appearance=0 (Flat): Flat border style"
      Height          =   375
      Left            =   240
      Top             =   3960
      Width           =   4000
   End
   Begin VB.ComboBox cboBold
      FontBold        =   -1  'True
      Height          =   315
      Left            =   240
      Top             =   4440
      Width           =   3000
   End
   Begin VB.Label lblCboBold
      Caption         =   "FontBold=True (bold text)"
      Height          =   375
      Left            =   240
      Top             =   4800
      Width           =   4000
   End
   Begin VB.ComboBox cboItalic
      FontItalic      =   -1  'True
      Height          =   315
      Left            =   240
      Top             =   5280
      Width           =   3000
   End
   Begin VB.Label lblCboItalic
      Caption         =   "FontItalic=True (italic text)"
      Height          =   375
      Left            =   240
      Top             =   5640
      Width           =   4000
   End
   Begin VB.ComboBox cboUnderline
      FontUnderline   =   -1  'True
      Height          =   315
      Left            =   240
      Top             =   6120
      Width           =   3000
   End
   Begin VB.Label lblCboUnderline
      Caption         =   "FontUnderline=True (underlined text)"
      Height          =   375
      Left            =   240
      Top             =   6480
      Width           =   4000
   End
   Begin VB.ComboBox cboFontArial
      FontName        =   "Arial"
      Height          =   315
      Left            =   240
      Top             =   6960
      Width           =   3000
   End
   Begin VB.Label lblCboFontArial
      Caption         =   "FontName=Arial"
      Height          =   375
      Left            =   240
      Top             =   7320
      Width           =   4000
   End
   Begin VB.Label lblCboColorGroup
      Caption         =   "Color Styles:"
      Height          =   375
      Left            =   240
      Top             =   7800
      Width           =   4000
   End
   Begin VB.ComboBox cboRedColor
      ForeColor       =   &H0000FF&
      Height          =   315
      Left            =   240
      Top             =   8280
      Width           =   3000
   End
   Begin VB.Label lblCboRedColor
      Caption         =   "ForeColor=Red (255,0,0) for text color"
      Height          =   375
      Left            =   240
      Top             =   8640
      Width           =   4000
   End
   Begin VB.ComboBox cboYellowBack
      BackColor       =   &HFFFF&
      Height          =   315
      Left            =   240
      Top             =   9120
      Width           =   3000
   End
   Begin VB.Label lblCboYellowBack
      Caption         =   "BackColor=Yellow (255,255,0) for background"
      Height          =   375
      Left            =   240
      Top             =   9480
      Width           =   4000
   End
   Begin VB.ComboBox cboDisabled
      Enabled         =   0  'False
      Height          =   315
      Left            =   240
      Top             =   9960
      Width           =   3000
   End
   Begin VB.Label lblCboDisabled
      Caption         =   "Enabled=False (disabled, grayed out)"
      Height          =   375
      Left            =   240
      Top             =   10320
      Width           =   4000
   End
   Begin VB.ComboBox cboSorted
      Height          =   315
      Left            =   240
      Sorted          =   -1  'True
      Style           =   0  'Dropdown
      Top             =   10800
      Width           =   3000
   End
   Begin VB.Label lblCboSorted
      Caption         =   "Sorted=True: Items in list are automatically sorted alphabetically"
      Height          =   375
      Left            =   240
      Top             =   11160
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
