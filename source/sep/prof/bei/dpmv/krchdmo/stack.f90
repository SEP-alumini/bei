! Stack1 -- nearest neighbor Stack
!
! <in.H  Stack  slowfit=slowfit.H > out.H
!
!	slowfit.H  =	slowness(n1)  or  slowness(n1,n3)
!			
!	conjugate not coded yet.
!
!	mute=0
!	if( mute > 0)
!	  Data is weighted by sine squared inside a mute zone.
!	  The weight is zero above the line	t <       x * slope0
!	  The weight is one after the line      t >  tp + x * slopep
!	  Defaults:
!	  	slope0 = 1./1.45 = .69	sec/km
!	  	slopep = slope0
!	  	tp     = .150		sec
!
! keyword Stack
! JFC
!%
program zyxabc
implicit none
real, allocatable, dimension (:,:) :: data
real, allocatable, dimension (:) :: modl
real, allocatable, dimension (:) :: slow
integer n1, n2, n3, esize
integer hetch,putch
call initpar()
call doc('/home/kana/sep/prof/bei/dpmv/krchdmo/stack.rs')
if (0==hetch('n1','d',n1)) then
  call seperr('Could not obtain n1 from ')
end if
if (0/=putch('From : n1','d',n1)) then
  call seperr('trouble writing n1 to history file')
end if
if (0==hetch('n2','d',n2)) then
  call seperr('Could not obtain n2 from ')
end if
if (0/=putch('From : n2','d',n2)) then
  call seperr('trouble writing n2 to history file')
end if
if (0==hetch('n3','d',n3)) then
  n3=1
end if
if (0/=putch('From : n3','d',n3)) then
  call seperr('trouble writing n3 to history file')
end if
if (0==hetch('esize','d',esize)) then
  call seperr('Could not obtain esize from ')
end if
if (0/=putch('From : esize','d',esize)) then
  call seperr('trouble writing esize to history file')
end if
if (esize /=4) then
  call erexit('esize /= 4')
end if
allocate (data(n1,n2), modl(n1), slow(n1))
call dumb ( n1,n2,n3, data, modl, slow)
end program zyxabc 
subroutine dumb( n1,n2,n3, data, modl, slow)
integer	i1,i2,i3, n1,n2,n3
real	data(n1,n2), modl(n1), slow(n1), o1,d1,o2,d2,o3,d3, x, x0
real	tp,tm, slope0, slopep, slopem
integer CDPtype, n2vel, mute,auxpar
integer getch,hetch,putch
if (0==hetch('o1','f',o1)) then
  call seperr('Could not obtain o1 from ')
end if
if (0/=putch('From : o1','f',o1)) then
  call seperr('trouble writing o1 to history file')
end if
if (0==hetch('d1','f',d1)) then
  call seperr('Could not obtain d1 from ')
end if
if (0/=putch('From : d1','f',d1)) then
  call seperr('trouble writing d1 to history file')
end if
if (0==hetch('o2','f',o2)) then
  call seperr('Could not obtain o2 from ')
end if
if (0/=putch('From : o2','f',o2)) then
  call seperr('trouble writing o2 to history file')
end if
if (0==hetch('d2','f',d2)) then
  call seperr('Could not obtain d2 from ')
end if
if (0/=putch('From : d2','f',d2)) then
  call seperr('trouble writing d2 to history file')
end if
if (0==hetch('o3','f',o3)) then
  call seperr('Could not obtain o3 from ')
end if
if (0/=putch('From : o3','f',o3)) then
  call seperr('trouble writing o3 to history file')
end if
if (0==hetch('d3','f',d3)) then
  call seperr('Could not obtain d3 from ')
end if
if (0/=putch('From : d3','f',d3)) then
  call seperr('trouble writing d3 to history file')
end if
if (0==hetch('CDPtype','d',CDPtype)) then
  CDPtype=1
end if
if (0/=putch('From : CDPtype','d',CDPtype)) then
  call seperr('trouble writing CDPtype to history file')
end if
if (0==getch('mute','d',mute)) then
  mute=0
end if
if (0/=putch('From : mute','d',mute)) then
  call seperr('trouble writing mute to history file')
end if
if ( mute > 0) then
  if (0==getch('tp','f',tp)) then
    tp=.150
  end if
  if (0/=putch('From : tp','f',tp)) then
    call seperr('trouble writing tp to history file')
  end if
  if (0==getch('tm','f',tm)) then
    tm=.150
  end if
  if (0/=putch('From : tm','f',tm)) then
    call seperr('trouble writing tm to history file')
  end if
  if (0==getch('slope0','f',slope0)) then
    slope0=1./1.45
  end if
  if (0/=putch('From : slope0','f',slope0)) then
    call seperr('trouble writing slope0 to history file')
  end if
  if (0==getch('slopep','f',slopep)) then
    slopep=slope0
  end if
  if (0/=putch('From : slopep','f',slopep)) then
    call seperr('trouble writing slopep to history file')
  end if
  if (0==getch('slopem','f',slopem)) then
    slopem=0
  end if
  if (0/=putch('From : slopem','f',slopem)) then
    call seperr('trouble writing slopem to history file')
  end if
end if
  if (0 .ne. putch ('label2','s','midpoint,km')) then
    call erexit('trouble writing to file ')
  end if
i1 = auxpar('n2','i', n2vel, 'slowfit')
if ( n2vel .eq. n3 ) then
  call putlin('one velocity for each midpoint')
else if ( n2vel .eq. 1  ) then
  call putlin('one velocity for whole line')
else
  call erexit('velocity_n2 \= data_n3')
end if 
  if (0 .ne. putch ( 'n2','i',1)) then
    call erexit('trouble writing to file ')
  end if
call hclose()
if (         n2vel /= n3 ) then
  call sreed( 'slowfit', slow, 4*n1)
end if
do i3= 1, n3  
  if ( n2vel .eq. n3 ) then
    call sreed( 'slowfit', slow, 4*n1)
  end if
  call sreed( 'in', data, 4*n1*n2)
  call null( modl, n1)
  x0 = o2 + (d2/CDPtype)*((i3-1)-((i3-1)/CDPtype)*CDPtype)
  do i2= 1, n2  
    x= x0 + d2*(i2-1)
    if ( mute > 0) then
      call mutter1( tp,slope0,slopep, o1,d1,x, data(1,i2),n1)
    end if
    call nmo1( 1, 1, slow, x, o1, d1, n1, modl, data(1,i2) )
  end do 
  call srite('out', modl, 4*n1) 
end do 
return
end 
