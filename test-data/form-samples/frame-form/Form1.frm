VERSION 5.00
Begin VB.Form Form1
   Caption         =   "Frame Samples"
   ClientHeight    =   10920
   ClientWidth     =   9000
   Begin VB.Label lblFrameLeftGroup
      Caption         =   "Frame Styles:"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.Frame frameDefault
      Caption         =   "Default Frame"
      Height          =   2000
      Left            =   240
      Top             =   600
      Width           =   3000
   End
   Begin VB.Label lblFrameDefault
      Caption         =   "Default Frame: 3D border with caption bar"
      Height          =   375
      Left            =   240
      Top             =   2640
      Width           =   4000
   End
   Begin VB.Frame frameNoCaption
      Caption         =   ""
      Height          =   1400
      Left            =   240
      Top             =   3120
      Width           =   3000
   End
   Begin VB.Label lblFrameNoCaption
      Caption         =   "Empty Caption: Frame with no title text"
      Height          =   375
      Left            =   240
      Top             =   4560
      Width           =   4000
   End
   Begin VB.Frame frameNoBorder
      BorderStyle     =   0  'None
      Caption         =   "No Border (BorderStyle=None)"
      Height          =   1400
      Left            =   240
      Top             =   5040
      Width           =   3000
   End
   Begin VB.Label lblFrameNoBorder
      Caption         =   "BorderStyle=0 (None): No visible border, frame still groups controls"
      Height          =   375
      Left            =   240
      Top             =   6480
      Width           =   4000
   End
   Begin VB.Frame frameFlat
      Appearance      =   0  'Flat
      Caption         =   "Flat Appearance"
      Height          =   2000
      Left            =   240
      Top             =   6960
      Width           =   3000
   End
   Begin VB.Label lblFrameFlat
      Caption         =   "Appearance=0 (Flat): Flat border style without 3D effect"
      Height          =   375
      Left            =   240
      Top             =   9000
      Width           =   4000
   End
   Begin VB.Label lblFrameRightGroup
      Caption         =   "Font and Color Options:"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   4000
   End
   Begin VB.Frame frameCustomFont
      Caption         =   "Custom Font Frame"
      FontBold        =   -1  'True
      FontName        =   "Arial"
      Height          =   2000
      Left            =   4800
      Top             =   600
      Width           =   3800
   End
   Begin VB.Label lblFrameCustomFont
      Caption         =   "FontName=Arial, FontBold=True for caption text"
      Height          =   375
      Left            =   4800
      Top             =   2640
      Width           =   4000
   End
   Begin VB.Frame frameCustomColor
      BackColor       =   &H8000000F&
      Caption         =   "Custom BackColor"
      ForeColor       =   &H000000FF&
      Height          =   2000
      Left            =   4800
      Top             =   3120
      Width           =   3800
   End
   Begin VB.Label lblFrameCustomColor
      Caption         =   "Custom BackColor and ForeColor (red text, custom background)"
      Height          =   375
      Left            =   4800
      Top             =   5160
      Width           =   4000
   End
   Begin VB.Frame frameClipControls
      Caption         =   "ClipControls=Clipped"
      ClipControls    =   1  'Clipped
      Height          =   2000
      Left            =   4800
      Top             =   5640
      Width           =   3800
   End
   Begin VB.Label lblFrameClipControls
      Caption         =   "ClipControls=1 (Clipped): Only frame area is redrawn"
      Height          =   375
      Left            =   4800
      Top             =   7680
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
