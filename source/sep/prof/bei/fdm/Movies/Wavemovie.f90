!	Finite Difference wave movie
program zyxabc
implicit none
real, allocatable, dimension (:,:,:) :: p
complex, allocatable, dimension (:) :: cd
complex, allocatable, dimension (:) :: q
integer nt,nx,nz, nw, nlam
real dx,dz,v
integer getch,putch
call initpar()
call doc('/home/kana/sep/prof/bei/fdm/movies/Wavemovie.rs')
  if (0>= getch('n3','d',nt )) then
    nt = 12
  end if
  if (0.ne.putch('Read  from par : nt ','d',nt)) then
    call erexit('Trouble writing nt to history')
  end if
  if (0>= getch('n2','d',nx )) then
    nx = 48
  end if
  if (0.ne.putch('Read  from par : nx ','d',nx)) then
    call erexit('Trouble writing nx to history')
  end if
  if (0>= getch('n1','d',nz )) then
    nz = 96
  end if
  if (0.ne.putch('Read  from par : nz ','d',nz)) then
    call erexit('Trouble writing nz to history')
  end if
  if (0>= getch('nw','d',nw )) then
    nw = 4
  end if
  if (0.ne.putch('Read  from par : nw ','d',nw)) then
    call erexit('Trouble writing nw to history')
  end if
  if (0>= getch('nlam','d',nlam )) then
    nlam = 4
  end if
  if (0.ne.putch('Read  from par : nlam ','d',nlam)) then
    call erexit('Trouble writing nlam to history')
  end if
  if (0>= getch('dx','f',dx )) then
    dx = 2
  end if
  if (0.ne.putch('Read  from par : dx ','f',dx)) then
    call erexit('Trouble writing dx to history')
  end if
  if (0>= getch('dz','f',dz )) then
    dz = 1
  end if
  if (0.ne.putch('Read  from par : dz ','f',dz)) then
    call erexit('Trouble writing dz to history')
  end if
  if (0>= getch('v','f',v )) then
    v = 1
  end if
  if (0.ne.putch('Read  from par : v ','f',v)) then
    call erexit('Trouble writing v to history')
  end if
allocate (p(nz,nx,nt))
allocate (cd(nx), q(nx))
call doit ( nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
end program zyxabc 
subroutine doit( nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
integer          nt, nx, nz, nw, nlam 
real				       dx,dz,v, p(nz,nx,nt)
complex						   cd(nx), q(nx)
call wavemovie(  nt, nx, nz, nw, nlam, dx,dz,v, p, cd, q)
call srite( 'out', p, nz*nx*nt*4)
call hclose()
return
end  
