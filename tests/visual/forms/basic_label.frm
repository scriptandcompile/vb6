VERSION 5.00
Begin VB.Form basic_label 
   Caption         =   "Test Form"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.Label Label1 
      Caption         =   "Hello World"
      ForeColor       =   &H000000FF&
      BackColor       =   &H00C8FFFF&
      Left            =   500
      Top             =   500
      Width           =   1500
      Height          =   300
   End
   Begin VB.TextBox Text1 
      Text            =   "Initial text"
      Left            =   500
      Top             =   1200
      Width           =   2000
      Height          =   285
   End
End
