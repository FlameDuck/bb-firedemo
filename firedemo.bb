Const glevel1=1
Const glevel2=2
Const glevel3=4

Const maxx=239
Const maxy=239

Const particle_life=1000

Global firebuffer=CreateBank(57600)
Global firebuffer1=CreateBank(57600)
Global logo=0
Global bt=0
Global creds=0

SeedRnd MilliSecs()

AppTitle"BlitzBasic Firedemo"

odd=1:quittime=0:qta=1

Dim gradient(255), col(4)

col(0)=$000000
col(1)=$400040
col(2)=$000080
col(3)=$C00000
col(4)=$FFFF00

SetupGradient()

Graphics 640,480
SetBuffer BackBuffer()

logo=LoadImage ("bb-firedemo.jpg")
bt=LoadImage("binarytherapy.bmp")

Type particle 
	Field x#,y#
	Field speed#,direction,angle,life
End Type

For i = 0 To 9
	p.particle=New particle
	p\x=0
	p\y=0
	p\speed#=Rnd (.2 , .6)
	p\direction=Rand(0,359)
	p\angle=p\direction
	p\life=particle_life
Next

cfb=firebuffer
cbb=firebuffer1

muzak=LoadSound("fire.ogg")

If muzak<>0
	LoopSound muzak
	mchan=PlaySound (muzak)
EndIf

Repeat
	Flip 0:Cls
	startime=MilliSecs()
	pcount=0

	For p.particle = Each particle
		pcount=pcount+1

		If p\x < -120 Then p\x = -120
		If p\x >  119 Then p\x =  119
		If p\y < -120 Then p\y = -120
		If p\y >  119 Then p\y =  119

		bofs=Int(p\x+120)+Int(p\y+120)*240

		valu=PeekByte(cfb,bofs)
		valu=valu+20

		If valu<80
			p\life=p\life-1
		EndIf

		If p\life <=0
			p\x=0
			p\y=0
			p\speed#=Rnd (.2 , .6)
			p\direction=Rand(0,359)
			p\angle=p\direction
			p\life=particle_life
		Else

			If valu>255 Then valu=255
			PokeByte cfb,bofs,valu

			surfangle = ATan2 ( p\y , p\x )

			p\x = p\x + p\speed * Cos( p\direction )
			p\y = p\y + p\speed * Sin( p\direction )

			dist = Sqr ( p\x*p\x + p\y*p\y )

			If dist>100
				p\angle =  surfangle - 180
			Else
				If p\angle = p\direction
					p\angle=Rand(0,360)
				EndIf
			EndIf

			p\angle=(p\angle + 360) Mod 360
			p\direction=(p\direction + 360) Mod 360

			If p\angle<p\direction
				angc=360+p\angle-p\direction
			Else
				angc=p\angle-p\direction
			EndIf

			If angc>180
				p\direction=p\direction-1
			ElseIf angc>0
				p\direction=p\direction+1
			EndIf

		EndIf
	Next

	For yco=0 To maxy
		For xco=0 To maxx

			rb=PeekByte ( cfb,xco+yco*240)
			If rb>0
				valu=rb*glevel3


				x1 = xco-1
				If x1<0 Then x1=x1+maxx

				x3 = xco+1
				If x3>maxx Then x3=x3-maxx

				y1 = yco-1
				If y1<0 Then y1=y1+maxy

				y3 = yco+1
				If y3>maxy Then y3=y3-maxy


				rb=PeekByte ( cfb ,  x1 + y1 * 240)
				valu=valu+rb*glevel1

				rb=PeekByte ( cfb , xco + y1 * 240)
				valu=valu+rb*glevel2

				rb=PeekByte ( cfb ,  x3 + y1 * 240)
				valu=valu+rb*glevel1


				rb=PeekByte ( cfb , x1 + yco * 240)
				valu=valu+rb*glevel2

				rb=PeekByte ( cfb , x3 + yco * 240)
				valu=valu+rb*glevel2


				rb=PeekByte ( cfb ,  x1 + y3 * 240)
				valu=valu+rb*glevel1

				rb=PeekByte ( cfb , xco + y3 * 240)
				valu=valu+rb*glevel2

				rb=PeekByte ( cfb ,  x3 + y3 * 240)
				valu=valu+rb*glevel1

				valu=valu Shr 4
				
				PokeByte cbb,xco + yco * 240 , valu

			EndIf
		Next
	Next

	If cfb=firebuffer
		cfb=firebuffer1:cbb=firebuffer
	Else
		cfb=firebuffer:cbb=firebuffer1
	EndIf

	LockBuffer BackBuffer()
	For yco=0 To maxy
		For xco=0 To maxx Step 4
			bofs=yco*240+xco
			i=PeekInt(cfb,bofs)
			valu=i And $FF
			If valu>0
				If valu>4
					valu=valu-4
				Else
					valu=0
				EndIf
				PokeByte cfb,bofs,valu

				If odd=1
					WritePixelFast 160+xco*2,yco*2,gradient(valu)
					WritePixelFast 161+xco*2,yco*2+1,gradient(valu)
				Else
					WritePixelFast 161+xco*2,yco*2,gradient(valu)
					WritePixelFast 160+xco*2,yco*2+1,gradient(valu)
				EndIf
			EndIf

			bofs=yco*240+xco+1
			valu=i Shr 8 And $FF
			If valu>0
				If valu>4
					valu=valu-4
				Else
					valu=0
				EndIf
				PokeByte cfb,bofs,valu

				If odd=1
					WritePixelFast 160+(xco+1)*2,yco*2,gradient(valu)
					WritePixelFast 161+(xco+1)*2,yco*2+1,gradient(valu)
				Else
					WritePixelFast 161+(xco+1)*2,yco*2,gradient(valu)
					WritePixelFast 160+(xco+1)*2,yco*2+1,gradient(valu)
				EndIf
			EndIf

			bofs=yco*240+xco+2
			valu=i Shr 16 And $FF
			If valu>0
				If valu>4
					valu=valu-4
				Else
					valu=0
				EndIf
				PokeByte cfb,bofs,valu

				If odd=1
					WritePixelFast 160+(xco+2)*2,yco*2,gradient(valu)
					WritePixelFast 161+(xco+2)*2,yco*2+1,gradient(valu)
				Else
					WritePixelFast 161+(xco+2)*2,yco*2,gradient(valu)
					WritePixelFast 160+(xco+2)*2,yco*2+1,gradient(valu)
				EndIf
			EndIf

			bofs=yco*240+xco+3
			valu=i Shr 24; And $FF
			If valu>0
				If valu>4
					valu=valu-4
				Else
					valu=0
				EndIf
				PokeByte cfb,bofs,valu

				If odd=1
					WritePixelFast 160+(xco+3)*2,yco*2,gradient(valu)
					WritePixelFast 161+(xco+3)*2,yco*2+1,gradient(valu)
				Else
					WritePixelFast 161+(xco+3)*2,yco*2,gradient(valu)
					WritePixelFast 160+(xco+3)*2,yco*2+1,gradient(valu)
				EndIf
			EndIf

		Next
	Next
	odd=-odd
	UnlockBuffer BackBuffer()

	DrawBlock logo,-160+(quittime*2.5),0
	DrawBlock bt,640-quittime,466-Sin(angl#)*16



	;One beat each 14.4 frames = 12.5 angles a frame

	angl=angl+12.5
	If angl>180 Then angl=angl-180

	frametime=MilliSecs()-startime

	If frametime<30 And qta>0
		For i = 0 To 9

			p.particle=New particle
			p\x=0
			p\y=0
			p\speed#=Rnd (.2 , .6)
			p\direction=Rand(0,359)
			p\angle=p\direction
			p\life=particle_life

		Next
	EndIf

	If pcount>0
		part$="Featureing "+pcount+" real-time blurred particles."
		Text 640-StringWidth(part$),0,part$
	EndIf

	If KeyHit(1) And quittime=64
		Delete Each particle
		quittime=63:qta=-qta
	EndIf

	If quittime<64
		quittime=quittime+qta
		If muzak<>0
			ChannelVolume mchan,quittime/64.0
		EndIf
	EndIf

	While frametime<33
		frametime=MilliSecs()-startime
	Wend

Until quittime=0 And qta < 0

End

Function SetupGradient()

	While ofs<255

		For i=0 To 63
			perc#=i/63.0
			x1=col(grad) Shr 16 And $FF
			xco=col(grad) Shr 8 And $FF
			x3=col(grad) And $FF

			y1=col(grad+1) Shr 16 And $FF
			yco=col(grad+1) Shr 8 And $FF
			y3=col(grad+1) And $FF

			gradient(i+ofs)=$FF000000 + (x1*(1-perc)+y1*perc) Shl 16 + (xco*(1-perc)+yco*perc) Shl 8 + (x3*(1-perc)+y3*perc)

		Next
		ofs=ofs+i:grad=grad+1
	Wend

End Function