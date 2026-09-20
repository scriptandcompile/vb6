VERSION 5.00
Begin VB.Form Form1
   Caption         =   "TextBox Samples"
   ClientHeight    =   12720
   ClientWidth     =   9000
   Begin VB.Label lblTxtDefault
      Caption         =   "Default TextBox (single-line input)"
      Height          =   375
      Left            =   240
      Top             =   120
      Width           =   4000
   End
   Begin VB.TextBox txtDefault
      Text            =   "Default TextBox"
      Height          =   375
      Left            =   240
      Top             =   600
      Width           =   4000
   End
   Begin VB.Label lblTxtBorderNone
      Caption         =   "BorderStyle=0 (None): No border, text appears directly on form"
      Height          =   375
      Left            =   240
      Top             =   1080
      Width           =   4000
   End
   Begin VB.TextBox txtBorderNone
      BorderStyle     =   0  'None
      Text            =   "BorderStyle: None"
      Height          =   375
      Left            =   240
      Top             =   1560
      Width           =   4000
   End
   Begin VB.Label lblTxtMultiLine
      Caption         =   "MultiLine=True: Can display and edit multiple lines of text"
      Height          =   375
      Left            =   240
      Top             =   2040
      Width           =   4000
   End
   Begin VB.TextBox txtMultiLine
      Text            =   "Line 1 of multiline" & vbCr & "Line 2 of multiline" & vbCr & "Line 3 of multiline"
      Height          =   1815
      Left            =   240
      MultiLine       =   -1  'True
      Top             =   2520
      Width           =   4000
   End
   Begin VB.Label lblTxtMultiLineScrollBars
      Caption         =   "MultiLine=True + ScrollBars=Both: Shows scrollbars when text overflows"
      Height          =   375
      Left            =   240
      Top             =   4440
      Width           =   4000
   End
   Begin VB.TextBox txtMultiLineScrollBars
      Text            =   "ScrollBars=Both: Line 1" & vbCr & "Line 2" & vbCr & "Line 3" & vbCr & "Line 4" & vbCr & "Line 5" & vbCr & "Line 6" & vbCr & "Line 7" & vbCr & "Line 8" & vbCr & "Line 9" & vbCr & "Line 10"
      Height          =   1455
      Left            =   240
      MultiLine       =   -1  'True
      ScrollBars      =   3  'Both
      Top             =   4920
      Width           =   4000
   End
   Begin VB.Label lblTxtPasswordChar
      Caption         =   "PasswordChar=*: Input characters are masked"
      Height          =   375
      Left            =   240
      Top             =   6480
      Width           =   4000
   End
   Begin VB.TextBox txtPasswordChar
      Text            =   "SecretPassword123"
      Height          =   375
      Left            =   240
      PasswordChar    =   "*"
      Top             =   6960
      Width           =   4000
   End
   Begin VB.Label lblTxtMaxLength
      Caption         =   "MaxLength=5: Only 5 characters can be entered"
      Height          =   375
      Left            =   240
      Top             =   7440
      Width           =   4000
   End
   Begin VB.TextBox txtMaxLength
      Text            =   "Max 5 chars"
      Height          =   375
      Left            =   240
      MaxLength       =   5
      Top             =   7920
      Width           =   4000
   End
   Begin VB.Label lblTxtAlignGroup
      Caption         =   "Text Alignment:"
      Height          =   375
      Left            =   240
      Top             =   8400
      Width           =   4000
   End
   Begin VB.TextBox txtAlignmentLeft
      Text            =   "Left Justify"
      Height          =   375
      Left            =   240
      Top             =   8880
      Width           =   4000
   End
   Begin VB.Label lblTxtAlignLeft
      Caption         =   "Alignment=0 (Left Justify): Default, text starts at left"
      Height          =   375
      Left            =   240
      Top             =   9300
      Width           =   4000
   End
   Begin VB.TextBox txtAlignmentCenter
      Alignment       =   2  'Center
      Text            =   "Center"
      Height          =   375
      Left            =   240
      Top             =   9720
      Width           =   4000
   End
   Begin VB.Label lblTxtAlignCenter
      Caption         =   "Alignment=2 (Center): Text is centered in the box"
      Height          =   375
      Left            =   240
      Top             =   10140
      Width           =   4000
   End
   Begin VB.TextBox txtAlignmentRight
      Alignment       =   1  'Right Justify
      Text            =   "Right Justify"
      Height          =   375
      Left            =   240
      Top             =   10560
      Width           =   4000
   End
   Begin VB.Label lblTxtAlignRight
      Caption         =   "Alignment=1 (Right Justify): Text is right-aligned"
      Height          =   375
      Left            =   240
      Top             =   10980
      Width           =   4000
   End
   Begin VB.Label lblTxtLocked
      Caption         =   "Locked=True: Read-only, user cannot edit the text"
      Height          =   375
      Left            =   240
      Top             =   11400
      Width           =   4000
   End
   Begin VB.TextBox txtLocked
      Text            =   "Locked=True (read-only)"
      Height          =   375
      Left            =   240
      Locked          =   -1  'True
      Top             =   11880
      Width           =   4000
   End
   Begin VB.Label lblTxtFontGroup
      Caption         =   "Font Styles:"
      Height          =   375
      Left            =   4800
      Top             =   120
      Width           =   4000
   End
   Begin VB.TextBox txtFontArial
      Text            =   "Arial 14pt Bold"
      FontBold        =   -1  'True
      FontName        =   "Arial"
      FontSize        =   14
      Height          =   375
      Left            =   4800
      Top             =   600
      Width           =   3800
   End
   Begin VB.Label lblTxtFontArial
      Caption         =   "FontName=Arial, FontSize=14, FontBold=True"
      Height          =   375
      Left            =   4800
      Top             =   1020
      Width           =   4000
   End
   Begin VB.TextBox txtFontTimes
      Text            =   "Times New Roman 12pt"
      FontName        =   "Times New Roman"
      Height          =   375
      Left            =   4800
      Top             =   1500
      Width           =   3800
   End
   Begin VB.Label lblTxtFontTimes
      Caption         =   "FontName=Times New Roman"
      Height          =   375
      Left            =   4800
      Top             =   1920
      Width           =   4000
   End
   Begin VB.TextBox txtFontCourier
      Text            =   "Courier New 11pt"
      FontName        =   "Courier New"
      Height          =   375
      Left            =   4800
      Top             =   2400
      Width           =   3800
   End
   Begin VB.Label lblTxtFontCourier
      Caption         =   "FontName=Courier New (monospace font)"
      Height          =   375
      Left            =   4800
      Top             =   2820
      Width           =   4000
   End
   Begin VB.TextBox txtFontBoldItalic
      Text            =   "Bold + Italic"
      FontBold        =   -1  'True
      FontItalic      =   -1  'True
      Height          =   375
      Left            =   4800
      Top             =   3300
      Width           =   3800
   End
   Begin VB.Label lblTxtBoldItalic
      Caption         =   "FontBold=True + FontItalic=True"
      Height          =   375
      Left            =   4800
      Top             =   3720
      Width           =   4000
   End
   Begin VB.TextBox txtFontUnderline
      Text            =   "Underlined"
      FontUnderline   =   -1  'True
      Height          =   375
      Left            =   4800
      Top             =   4200
      Width           =   3800
   End
   Begin VB.Label lblTxtFontUnderline
      Caption         =   "FontUnderline=True"
      Height          =   375
      Left            =   4800
      Top             =   4620
      Width           =   4000
   End
   Begin VB.Label lblTxtColorGroup
      Caption         =   "Text/Background Colors:"
      Height          =   375
      Left            =   4800
      Top             =   5100
      Width           =   4000
   End
   Begin VB.TextBox txtForeColorRed
      ForeColor       =   &H0000FF&
      Text            =   "Red Text (255,0,0)"
      Height          =   375
      Left            =   4800
      Top             =   5580
      Width           =   3800
   End
   Begin VB.Label lblTxtForeColorRed
      Caption         =   "ForeColor=Red (255,0,0)"
      Height          =   375
      Left            =   4800
      Top             =   6000
      Width           =   4000
   End
   Begin VB.TextBox txtForeColorBlue
      ForeColor       =   &HFF0000&
      Text            =   "Blue Text (0,0,255)"
      Height          =   375
      Left            =   4800
      Top             =   6480
      Width           =   3800
   End
   Begin VB.Label lblTxtForeColorBlue
      Caption         =   "ForeColor=Blue (0,0,255)"
      Height          =   375
      Left            =   4800
      Top             =   6900
      Width           =   4000
   End
   Begin VB.TextBox txtBackColorYellow
      BackColor       =   &HFFFF&
      Text            =   "Yellow Background"
      Height          =   375
      Left            =   4800
      Top             =   7380
      Width           =   3800
   End
   Begin VB.Label lblTxtBackColorYellow
      Caption         =   "BackColor=Yellow (255,255,0) for background"
      Height          =   375
      Left            =   4800
      Top             =   7800
      Width           =   4000
   End
   Begin VB.Label lblTxtAppearanceGroup
      Caption         =   "Appearance Styles:"
      Height          =   375
      Left            =   4800
      Top             =   8280
      Width           =   4000
   End
   Begin VB.TextBox txtAppearance3D
      Text            =   "Appearance: 3D (Default)"
      Height          =   375
      Left            =   4800
      Top             =   8760
      Width           =   3800
   End
   Begin VB.Label lblTxtAppearance3D
      Caption         =   "Appearance=1 (3D): Default, button-like border (default)"
      Height          =   375
      Left            =   4800
      Top             =   9180
      Width           =   4000
   End
   Begin VB.TextBox txtAppearanceFlat
      Text            =   "Appearance: Flat"
      Appearance      =   0
      Height          =   375
      Left            =   4800
      Top             =   9660
      Width           =   3800
   End
   Begin VB.Label lblTxtAppearanceFlat
      Caption         =   "Appearance=0 (Flat): No 3D effect, flat border"
      Height          =   375
      Left            =   4800
      Top             =   10080
      Width           =   4000
   End
End
Attribute VB_Name = "Form1"
Attribute VB_GlobalNameSpace = False
Attribute VB_Creatable = False
Attribute VB_PredeclaredId = True
Attribute VB_Exposed = False
Option Explicit
