VERSION 5.00
Begin VB.Form Form1
   Caption         =   "Line Samples"
   ClientHeight    =   11400
   ClientWidth     =   9000
   Begin VB.Label lblLineHorizontal
      Caption         =   "Horizontal Line (same Y1 and Y2)"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.Line lineHorizontal
      BorderColor     =   &H0&
      X1              =   240
      X2              =   4240
      Y1              =   600
      Y2              =   600
   End
   Begin VB.Label lblLineVertical
      Caption         =   "Vertical Line (same X1 and X2)"
      Height          =   375
      Left            =   240
      Top             =   1200
      Width           =   4000
   End
   Begin VB.Line lineVertical
      BorderColor     =   &H0&
      X1              =   800
      X2              =   800
      Y1              =   1560
      Y2              =   2960
   End
   Begin VB.Label lblLineDiagonal
      Caption         =   "Diagonal Line (top-left to bottom-right)"
      Height          =   375
      Left            =   240
      Top             =   3120
      Width           =   4000
   End
   Begin VB.Line lineDiagonal
      BorderColor     =   &H0&
      X1              =   240
      X2              =   4240
      Y1              =   3480
      Y2              =   4880
   End
   Begin VB.Label lblLineDiagonalReverse
      Caption         =   "Reverse Diagonal (top-right to bottom-left)"
      Height          =   375
      Left            =   240
      Top             =   5040
      Width           =   4000
   End
   Begin VB.Line lineDiagonalReverse
      BorderColor     =   &H0&
      X1              =   4240
      X2              =   240
      Y1              =   5400
      Y2              =   6800
   End
   Begin VB.Label lblLineRed
      Caption         =   "Red Line (BorderColor=&H0000FF, BorderWidth=2)"
      Height          =   375
      Left            =   240
      Top             =   7200
      Width           =   4000
   End
   Begin VB.Line lineRed
      BorderColor     =   &H0000FF&
      BorderWidth     =   2
      X1              =   240
      X2              =   4240
      Y1              =   7560
      Y2              =   7560
   End
   Begin VB.Label lblLineBlueThick
      Caption         =   "Blue Thick Line (BorderColor=&HFF0000, BorderWidth=4)"
      Height          =   375
      Left            =   240
      Top             =   7920
      Width           =   4000
   End
   Begin VB.Line lineBlueThick
      BorderColor     =   &HFF0000&
      BorderWidth     =   4
      X1              =   240
      X2              =   4240
      Y1              =   8280
      Y2              =   8280
   End
   Begin VB.Label lblLineGreenWide
      Caption         =   "Green Wide Line (BorderColor=&H00FF00, BorderWidth=6)"
      Height          =   375
      Left            =   240
      Top             =   8640
      Width           =   4000
   End
   Begin VB.Line lineGreenWide
      BorderColor     =   &H00FF00&
      BorderWidth     =   6
      X1              =   240
      X2              =   4240
      Y1              =   9000
      Y2              =   9000
   End
   Begin VB.Label lblLinePurpleThin
      Caption         =   "Purple Thin Line (BorderColor=&H800080, BorderWidth=1)"
      Height          =   375
      Left            =   240
      Top             =   9360
      Width           =   4000
   End
   Begin VB.Line linePurpleThin
      BorderColor     =   &H800080&
      BorderWidth     =   1
      X1              =   240
      X2              =   4240
      Y1              =   9720
      Y2              =   9720
   End
   Begin VB.Label lblLineCross
      Caption         =   "X Pattern (Two crossing diagonal lines)"
      Height          =   375
      Left            =   240
      Top             =   10080
      Width           =   4000
   End
   Begin VB.Line lineDiagRed
      BorderColor     =   &H0000FF&
      BorderWidth     =   3
      X1              =   240
      X2              =   3000
      Y1              =   10440
      Y2              =   11240
   End
   Begin VB.Line lineDiagBlue
      BorderColor     =   &HFF0000&
      BorderWidth     =   3
      X1              =   3000
      X2              =   240
      Y1              =   10440
      Y2              =   11240
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
