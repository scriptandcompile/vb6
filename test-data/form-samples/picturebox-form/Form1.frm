VERSION 5.00
Begin VB.Form Form1
   Caption         =   "PictureBox Samples"
   ClientHeight    =   10920
   ClientWidth     =   9000
   Begin VB.Label lblPicLeftGroup
      Caption         =   "PictureBox Styles:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.PictureBox picDefault
      Height          =   1400
      Left            =   240
      Top             =   600
      Width           =   3000
   End
   Begin VB.Label lblPicDefault
      Caption         =   "Default PictureBox: Standard 3D border container"
      Height          =   375
      Left            =   240
      Top             =   2040
      Width           =   4000
   End
   Begin VB.PictureBox picNoBorder
      BorderStyle     =   0  'None
      Height          =   1400
      Left            =   240
      Top             =   2520
      Width           =   3000
   End
   Begin VB.Label lblPicNoBorder
      Caption         =   "BorderStyle=0 (None): No visible border"
      Height          =   375
      Left            =   240
      Top             =   3960
      Width           =   4000
   End
   Begin VB.PictureBox picFlat
      Appearance      =   0  'Flat
      Height          =   1400
      Left            =   240
      Top             =   4440
      Width           =   3000
   End
   Begin VB.Label lblPicFlat
      Caption         =   "Appearance=0 (Flat): Flat border style"
      Height          =   375
      Left            =   240
      Top             =   5880
      Width           =   4000
   End
   Begin VB.PictureBox picCustomColor
      BackColor       =   &H8000000F&
      Height          =   1400
      Left            =   240
      Top             =   6360
      Width           =   3000
   End
   Begin VB.Label lblPicCustomColor
      Caption         =   "Custom BackColor: Colored background area"
      Height          =   375
      Left            =   240
      Top             =   7800
      Width           =   4000
   End
   Begin VB.PictureBox picTransparentFont
      FontTransparent =   -1  'True
      Height          =   1400
      Left            =   240
      Top             =   8280
      Width           =   3000
   End
   Begin VB.Label lblPicTransparentFont
      Caption         =   "FontTransparent=True: Text drawn with transparent background"
      Height          =   375
      Left            =   240
      Top             =   9720
      Width           =   4000
   End
   Begin VB.Label lblPicAlignGroup
      Caption         =   "Auto-Layout Alignment Examples:"
      Height          =   375
      Left            =   3480
      Top             =   120
      Width           =   5200
   End
   Begin VB.PictureBox picAlignTop
      Align           =   1  'Align Top
      Height          =   500
      Left            =   3480
      Top             =   600
      Width           =   5200
   End
   Begin VB.Label lblPicAlignTop
      Caption         =   "Align=1 (Top): Fills top of form, stretches full width"
      Height          =   375
      Left            =   3480
      Top             =   1140
      Width           =   5200
   End
   Begin VB.PictureBox picAlignBottom
      Align           =   2  'Align Bottom
      Height          =   500
      Left            =   3480
      Top             =   1620
      Width           =   5200
   End
   Begin VB.Label lblPicAlignBottom
      Caption         =   "Align=2 (Bottom): Fills bottom of form, stretches full width"
      Height          =   375
      Left            =   3480
      Top             =   2160
      Width           =   5200
   End
   Begin VB.PictureBox picAlignLeft
      Align           =   3  'Align Left
      Height          =   6500
      Left            =   3480
      Top             =   2640
      Width           =   500
   End
   Begin VB.Label lblPicAlignLeft
      Caption         =   "Align=3 (Left): Fills left side of form, stretches full height"
      Height          =   375
      Left            =   3480
      Top             =   9180
      Width           =   5200
   End
   Begin VB.PictureBox picAlignRight
      Align           =   4  'Align Right
      Height          =   6500
      Left            =   3480
      Top             =   9660
      Width           =   500
   End
   Begin VB.Label lblPicAlignRight
      Caption         =   "Align=4 (Right): Fills right side of form, stretches full height"
      Height          =   375
      Left            =   3480
      Top             =   10200
      Width           =   5200
   End
   Begin VB.Label lblPicStyleGroup
      Caption         =   "Font and Color Options:"
      Height          =   375
      Left            =   3480
      Top             =   10680
      Width           =   5200
   End
   Begin VB.PictureBox picCustomFont
      FontBold        =   -1  'True
      FontName        =   "Arial"
      Height          =   1400
      Left            =   3480
      Top             =   11160
      Width           =   3000
   End
   Begin VB.Label lblPicCustomFont
      Caption         =   "FontName=Arial, FontBold=True for text drawn on picture"
      Height          =   375
      Left            =   3480
      Top             =   12600
      Width           =   4000
   End
   Begin VB.PictureBox picCustomForeColor
      ForeColor       =   &H000000FF&
      Height          =   1400
      Left            =   3480
      Top             =   13080
      Width           =   3000
   End
   Begin VB.Label lblPicCustomForeColor
      Caption         =   "ForeColor=Red: Red color for text/graphic output"
      Height          =   375
      Left            =   3480
      Top             =   14520
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
