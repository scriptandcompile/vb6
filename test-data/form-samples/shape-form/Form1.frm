VERSION 5.00
Begin VB.Form Form1
   Caption         =   "Shape Samples"
   ClientHeight    =   12720
   ClientWidth     =   9000
   Begin VB.Label lblShpShapeTypes
      Caption         =   "Shape Types (geometric forms):"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.Shape shpRectangle
      Height          =   1000
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   600
      Width           =   1500
   End
   Begin VB.Label lblShpRectangle
      Caption         =   "Shape=0 (Rectangle): Standard rectangle shape"
      Height          =   375
      Left            =   240
      Top             =   1640
      Width           =   4000
   End
   Begin VB.Shape shpSquare
      Height          =   1000
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   2040
      Width           =   1000
   End
   Begin VB.Label lblShpSquare
      Caption         =   "Shape=0 (Rectangle) with equal Width/Height: Square"
      Height          =   375
      Left            =   240
      Top             =   3080
      Width           =   4000
   End
   Begin VB.Shape shpRoundedRect
      Height          =   1000
      Left            =   240
      Shape           =   1  'Rounded Rectangle
      Top             =   3520
      Width           =   1500
   End
   Begin VB.Label lblShpRoundedRect
      Caption         =   "Shape=1 (Rounded Rectangle): Rectangle with rounded corners"
      Height          =   375
      Left            =   240
      Top             =   4560
      Width           =   4000
   End
   Begin VB.Shape shpRoundSquare
      Height          =   1000
      Left            =   240
      Shape           =   2  'Round Square
      Top             =   5000
      Width           =   1000
   End
   Begin VB.Label lblShpRoundSquare
      Caption         =   "Shape=2 (Round Square): Square with fully rounded corners (circle-like)"
      Height          =   375
      Left            =   240
      Top             =   6040
      Width           =   4000
   End
   Begin VB.Shape shpOval
      Height          =   1000
      Left            =   240
      Shape           =   3  'Oval
      Top             =   6480
      Width           =   1500
   End
   Begin VB.Label lblShpOval
      Caption         =   "Shape=3 (Oval): Elliptical/oval shape"
      Height          =   375
      Left            =   240
      Top             =   7520
      Width           =   4000
   End
   Begin VB.Shape shpCircle
      Height          =   1000
      Left            =   240
      Shape           =   4  'Circle
      Top             =   7920
      Width           =   1000
   End
   Begin VB.Label lblShpCircle
      Caption         =   "Shape=4 (Circle): Perfect circle (equal Width/Height)"
      Height          =   375
      Left            =   240
      Top             =   8960
      Width           =   4000
   End
   Begin VB.Label lblShpBorderStyle
      Caption         =   "Border Styles:"
      Height          =   375
      Left            =   240
      Top             =   9440
      Width           =   4000
   End
   Begin VB.Shape shpRectangleRed
      BackColor       =   &H8000000F&
      BorderColor     =   &HFF0000&
      BorderWidth     =   3
      Height          =   800
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   9920
      Width           =   1200
   End
   Begin VB.Label lblShpRed
      Caption         =   "BorderColor=Red, BorderWidth=3 (thick red border)"
      Height          =   375
      Left            =   240
      Top             =   10760
      Width           =   4000
   End
   Begin VB.Shape shpRectDashed
      BackColor       =   &H8000000F&
      BorderColor     =   &HFF0000&
      BorderWidth     =   2
      DrawStyle       =   2  'Dash
      Height          =   800
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   11240
      Width           =   1200
   End
   Begin VB.Label lblShpDashed
      Caption         =   "DrawStyle=2 (Dash): Dashed border line"
      Height          =   375
      Left            =   240
      Top             =   12080
      Width           =   4000
   End
   Begin VB.Shape shpRectDotted
      BackColor       =   &H8000000F&
      BorderColor     =   &HFF00&
      BorderWidth     =   2
      DrawStyle       =   4  'Dot
      Height          =   800
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   12520
      Width           =   1200
   End
   Begin VB.Label lblShpDotted
      Caption         =   "DrawStyle=4 (Dot): Dotted border line"
      Height          =   375
      Left            =   240
      Top             =   13360
      Width           =   4000
   End
   Begin VB.Shape shpRectDashDot
      BackColor       =   &H8000000F&
      BorderColor     =   &H0000FF&
      BorderWidth     =   2
      DrawStyle       =   3  'Dash Dot
      Height          =   800
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   13800
      Width           =   1200
   End
   Begin VB.Label lblShpDashDot
      Caption         =   "DrawStyle=3 (Dash Dot): Alternating dash and dot border"
      Height          =   375
      Left            =   240
      Top             =   14640
      Width           =   4000
   End
   Begin VB.Shape shpRectWideBorder
      BackColor       =   &H8000000F&
      BorderColor     =   &H80000012&
      BorderWidth     =   6
      Height          =   800
      Left            =   240
      Shape           =   0  'Rectangle
      Top             =   15120
      Width           =   1200
   End
   Begin VB.Label lblShpWideBorder
      Caption         =   "BorderWidth=6 (very thick border)"
      Height          =   375
      Left            =   240
      Top             =   15960
      Width           =   4000
   End
   Begin VB.Label lblShpFillGroup
      Caption         =   "Fill Styles:"
      Height          =   240
      Left            =   240
      Top             =   16440
      Width           =   4000
   End
   Begin VB.Shape shpOvalFilled
      BackColor       =   &H8000000F&
      FillColor       =   &HFF00&
      FillStyle       =   1  'Opaque
      Height          =   800
      Left            =   2040
      Shape           =   3  'Oval
      Top             =   1680
      Width           =   1200
   End
   Begin VB.Label lblShpOpaque
      Caption         =   "FillStyle=1 (Opaque) + FillColor=Green: Fully filled shape"
      Height          =   375
      Left            =   2040
      Top             =   2520
      Width           =   4000
   End
   Begin VB.Shape shpCircleFilled
      BackColor       =   &H8000000F&
      FillColor       =   &HFF0000&
      FillStyle       =   1  'Opaque
      Height          =   800
      Left            =   2040
      Shape           =   4  'Circle
      Top             =   2880
      Width           =   800
   End
   Begin VB.Label lblShpFilledCircle
      Caption         =   "Filled Circle with FillColor=Red"
      Height          =   375
      Left            =   2040
      Top             =   3720
      Width           =   4000
   End
   Begin VB.Shape shpTransparentRect
      BackColor       =   &H8000000F&
      BackStyle       =   0  'Transparent
      BorderColor     =   &HFF00&
      Height          =   800
      Left            =   3480
      Shape           =   0  'Rectangle
      Top             =   1680
      Width           =   1200
   End
   Begin VB.Label lblShpTransparent
      Caption         =   "BackStyle=0 (Transparent): No fill visible, only border shown"
      Height          =   375
      Left            =   3480
      Top             =   2520
      Width           =   4000
   End
   Begin VB.Shape shpTransparentOval
      BackColor       =   &H8000000F&
      BackStyle       =   0  'Transparent
      BorderColor     =   &HFF0000&
      BorderWidth     =   2
      Height          =   800
      Left            =   3480
      Shape           =   3  'Oval
      Top             =   2880
      Width           =   1200
   End
   Begin VB.Label lblShpTransparentOval
      Caption         =   "Transparent Oval with Red Border"
      Height          =   375
      Left            =   3480
      Top             =   3720
      Width           =   4000
   End
   Begin VB.Shape shpThinRect
      BackColor       =   &H8000000F&
      BorderWidth     =   1
      Height          =   600
      Left            =   3480
      Shape           =   0  'Rectangle
      Top             =   4200
      Width           =   900
   End
   Begin VB.Label lblShpThin
      Caption         =   "BorderWidth=1 (thin border, minimum thickness)"
      Height          =   375
      Left            =   3480
      Top             =   4840
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
