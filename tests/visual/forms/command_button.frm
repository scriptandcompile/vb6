VERSION 5.00
Begin VB.Form command_button 
   Caption         =   "Buttons"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.CommandButton cmdOK 
      Caption         =   "OK"
      Left            =   500
      Top             =   500
      Width           =   1200
      Height          =   480
   End
   Begin VB.CommandButton cmdCancel 
      Caption         =   "Cancel"
      Enabled         =   0
      Left            =   1900
      Top             =   500
      Width           =   1200
      Height          =   480
   End
End
