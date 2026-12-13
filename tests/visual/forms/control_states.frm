VERSION 5.00
Begin VB.Form control_states 
   Caption         =   "Control States"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.Label lblHidden 
      Caption         =   "Invisible"
      Visible         =   0
      Left            =   500
      Top             =   500
      Width           =   1500
      Height          =   300
   End
   Begin VB.TextBox txtDisabled 
      Text            =   "Disabled"
      Enabled         =   0
      Left            =   500
      Top             =   900
      Width           =   1500
      Height          =   285
   End
   Begin VB.CheckBox chkAgree 
      Caption         =   "Agree"
      Value           =   1
      Left            =   500
      Top             =   1300
      Width           =   1500
      Height          =   300
   End
   Begin VB.OptionButton optOne 
      Caption         =   "One"
      Value           =   1
      Left            =   500
      Top             =   1700
      Width           =   1500
      Height          =   300
   End
End
