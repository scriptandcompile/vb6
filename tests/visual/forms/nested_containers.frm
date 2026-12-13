VERSION 5.00
Begin VB.Form nested_containers 
   Caption         =   "Nested Containers"
   ClientHeight    =   3000
   ClientWidth     =   4000
   ScaleHeight     =   3000
   ScaleWidth      =   4000
   Begin VB.Frame Frame1 
      Caption         =   "Panel"
      Left            =   300
      Top             =   300
      Width           =   3000
      Height          =   2000
      Begin VB.PictureBox Pic1 
         Left            =   200
         Top             =   400
         Width           =   1500
         Height          =   900
         Begin VB.Label lblInside 
            Caption         =   "Inside"
            Left            =   100
            Top             =   100
            Width           =   900
            Height          =   300
         End
         Begin VB.CheckBox chkNested 
            Caption         =   "Nested"
            Left            =   100
            Top             =   500
            Width           =   1200
            Height          =   300
         End
      End
   End
End
