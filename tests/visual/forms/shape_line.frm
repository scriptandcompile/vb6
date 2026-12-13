VERSION 5.00
Begin VB.Form shape_line 
   Caption         =   "Shape and Line"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.Shape Shape1 
      Shape           =   3
      BorderWidth     =   2
      Left            =   400
      Top             =   400
      Width           =   1200
      Height          =   900
   End
   Begin VB.Line Line1 
      X1              =   300
      Y1              =   1800
      X2              =   2400
      Y2              =   1800
      BorderWidth     =   2
   End
End
