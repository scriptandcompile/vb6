VERSION 5.00
Begin VB.Form checkboxes 
   Caption         =   "Checkbox Matrix"
   ClientHeight    =   7700
   ClientWidth     =   12300
   ScaleHeight     =   7700
   ScaleWidth      =   12300
   Begin VB.CheckBox chkPlain 
      Caption         =   "Plain unchecked"
      Left            =   150
      Top             =   150
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkChecked 
      Caption         =   "Checked"
      Value           =   1
      Left            =   150
      Top             =   590
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkGrayed 
      Caption         =   "Grayed"
      Value           =   2
      Left            =   150
      Top             =   1030
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkDisabled 
      Caption         =   "Checked and disabled"
      Value           =   1
      Enabled         =   0
      Left            =   150
      Top             =   1470
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkDisabledOff 
      Caption         =   "Unchecked and disabled"
      Enabled         =   0
      Left            =   150
      Top             =   1910
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkRtl 
      Caption         =   "Right-to-left caption"
      Value           =   1
      RightToLeft     =   -1
      Left            =   150
      Top             =   2350
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkAlignRight 
      Caption         =   "Box on the right"
      Value           =   1
      Alignment       =   1
      Left            =   150
      Top             =   2790
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkFlat 
      Caption         =   "Flat appearance"
      Value           =   1
      Appearance      =   0
      Left            =   150
      Top             =   3230
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkRed 
      Caption         =   "Red caption"
      Value           =   1
      ForeColor       =   &HFF&
      Left            =   150
      Top             =   3670
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkYellow 
      Caption         =   "Yellow background"
      Value           =   1
      BackColor       =   &HFFFF&
      Left            =   150
      Top             =   4110
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkBoldFont 
      Caption         =   "Bold caption"
            BeginProperty Font 
         Name            =   "MS Sans Serif"
         Size            =   8.25
         Charset         =   0
         Weight          =   700
         Underline       =   0
         Italic          =   0
         Strikethrough   =   0
      EndProperty 
      Left            =   150
      Top             =   4550
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkMnemonic 
      Caption         =   "&Accelerator caption"
      Left            =   150
      Top             =   4990
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkUnicode 
      Caption         =   "Café, naïve — accents and an em dash"
      Value           =   1
      Left            =   150
      Top             =   5430
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkGraphical 
      Caption         =   "Graphical checked"
      Value           =   1
      Style           =   1
      Left            =   150
      Top             =   5870
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkGraphicalOff 
      Caption         =   "Graphical unchecked"
      Style           =   1
      Left            =   150
      Top             =   6310
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkCombo 
      Caption         =   "Red on yellow checked"
      Value           =   1
      ForeColor       =   &HFF&
      BackColor       =   &HFFFF&
      Left            =   150
      Top             =   6750
      Width           =   5850
      Height          =   300
   End
   Begin VB.CheckBox chkHidden 
      Caption         =   "Hidden checked"
      Value           =   1
      Visible         =   0
      Left            =   150
      Top             =   7190
      Width           =   5850
      Height          =   300
   End
End

