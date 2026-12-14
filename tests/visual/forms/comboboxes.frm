VERSION 5.00
Begin VB.Form comboboxes 
   Caption         =   "Combobox Matrix"
   ClientHeight    =   9400
   ClientWidth     =   12300
   ScaleHeight     =   9400
   ScaleWidth      =   12300
   Begin VB.ComboBox cboEmptyDrop 
      Style           =   0  'Dropdown Combo
      Left            =   150
      Top             =   150
      Width           =   3600
      Height          =   324
      TabIndex        =   0
   End
   Begin VB.ComboBox cboEmptyList 
      Style           =   2  'Dropdown List
      Left            =   150
      Top             =   590
      Width           =   3600
      Height          =   324
      TabIndex        =   1
   End
   Begin VB.ComboBox cboEmptySimple 
      Style           =   1  'Simple Combo
      Left            =   150
      Top             =   1030
      Width           =   3600
      Height          =   900
      TabIndex        =   2
   End
   Begin VB.ComboBox cboManyList 
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":000C
      Text            =   "Alpha"
      Left            =   150
      Top             =   2030
      Width           =   3600
      Height          =   324
      TabIndex        =   3
   End
   Begin VB.ComboBox cboManySimple 
      Style           =   1  'Simple Combo
      List            =   "comboboxes.frx":0070
      Left            =   150
      Top             =   2470
      Width           =   3600
      Height          =   1500
      TabIndex        =   4
   End
   Begin VB.ComboBox cboTypedText 
      Style           =   0  'Dropdown Combo
      Text            =   "Typed value"
      Left            =   150
      Top             =   4070
      Width           =   3600
      Height          =   324
      TabIndex        =   5
   End
   Begin VB.ComboBox cboDisabled 
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":00D4
      Enabled         =   0
      Text            =   "Disabled one"
      Left            =   150
      Top             =   4510
      Width           =   3600
      Height          =   324
      TabIndex        =   6
   End
   Begin VB.ComboBox cboColors 
      Style           =   2  'Dropdown List
      ForeColor       =   &HFF&
      BackColor       =   &HFFFF&
      List            =   "comboboxes.frx":00F4
      Text            =   "Red on yellow"
      Left            =   150
      Top             =   4950
      Width           =   3600
      Height          =   324
      TabIndex        =   7
   End
   Begin VB.ComboBox cboBigFont 
      BeginProperty Font 
         Name            =   "Courier New"
         Size            =   14.25
         Charset         =   0
         Weight          =   700
         Underline       =   0   'False
         Italic          =   0   'False
         Strikethrough   =   0   'False
      EndProperty
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":0118
      Text            =   "Courier New large"
      Left            =   150
      Top             =   5390
      Width           =   3600
      Height          =   560
      TabIndex        =   8
   End
   Begin VB.ComboBox cboUnicodeSimple 
      Style           =   1  'Simple Combo
      List            =   "comboboxes.frx":0142
      Left            =   150
      Top             =   6010
      Width           =   3600
      Height          =   800
      TabIndex        =   9
   End
   Begin VB.ComboBox cboFlat 
      Appearance      =   0  'Flat
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":016A
      Text            =   "Flat appearance"
      Left            =   150
      Top             =   6910
      Width           =   3600
      Height          =   324
      TabIndex        =   10
   End
   Begin VB.ComboBox cboRtl 
      RightToLeft     =   -1
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":0191
      Text            =   "RTL first item"
      Left            =   150
      Top             =   7350
      Width           =   3600
      Height          =   324
      TabIndex        =   11
   End
   Begin VB.ComboBox cboLocked 
      Style           =   0  'Dropdown Combo
      Locked          =   -1
      Text            =   "Locked text"
      Left            =   150
      Top             =   7790
      Width           =   3600
      Height          =   324
      TabIndex        =   12
   End
   Begin VB.ComboBox cboHidden 
      Style           =   2  'Dropdown List
      List            =   "comboboxes.frx":01B6
      Visible         =   0
      Text            =   "Hidden combo"
      Left            =   150
      Top             =   8230
      Width           =   3600
      Height          =   324
      TabIndex        =   13
   End
   Begin VB.ComboBox cboNarrow 
      Style           =   0  'Dropdown Combo
      Left            =   150
      Top             =   8670
      Width           =   700
      Height          =   250
      TabIndex        =   14
   End
End
