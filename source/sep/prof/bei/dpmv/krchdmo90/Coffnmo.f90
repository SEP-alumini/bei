program Coffnmo
  ! Apply nmo to a common-offset plane
  !	<in.H Coffnmo adj=  velocity=2.0 > out.H
  !		adj=0 means nmi(model)  adj=1 means perform nmo
  ! Jim Black
  !%
  use sep
  use nnnmo
  use nmo_mod
  use mo_mod
  use interp
  use mutter
!	use prestack_mod

  implicit none
  integer                            :: n1,n2,n3, i1,i2,i3, adj,noffs,CDPtype, mute, int, stat
  logical                            :: ladj, lmute, pul = .true.
  real, dimension (:,:), allocatable :: modl, data
  real, dimension (:),   allocatable :: slowness
  real, dimension (1)                :: xs
  real                               :: velocity, t0,dt,dx,offset,h,doff,off0, tp,tm, slope0, slopep, slopem

  call sep_init ()
  call from_history (n1, n2, n3)
  call from_param ("adj",adj) ; ladj = (adj /= 0)
  call from_param ("mute",mute,0) ; lmute = (mute > 0)
  call from_param ("velocity",velocity,2.0)
  call from_history ("o1",t0)
  call from_history ("d1",dt)
  call from_history ("d2",dx)
  call from_history ("d3",doff)
  call from_history ("o3",off0)
  call from_history ("CDPtype",CDPtype,1)

  if (lmute) then
     call from_param ("tp",tp,.150)
     call from_param ("tm",tm,.150)
     call from_param ("slope0", slope0, 1./1.45)
     call from_param ("slopep", slopep, slope0)
     call from_param ("slopem", slopem, 0.)
  end if

  call from_param ("int", int, 1)
  call sep_close()

  allocate (data (n1,n2), modl (n1,n2), slowness (n1))
  slowness = 1. / velocity ! Currently limited to const velocity!

  call nnnmo_init (t0, t0, dt, n1)
  call mutter_init (n1)
  do i3=1, n3 
     if (ladj) then
        call sep_read (data) ! Read in common-offset plane
     else
        call sep_read (modl)
     end if
     ! Perform nmo on entire plane
     do i2=1, n2 
        offset = off0 + (doff/CDPtype)*( (i2-1) - ((i2-1)/CDPtype) * CDPtype )
        offset = offset + (i3-1) * doff
        xs = slowness*offset
        call nnnmo_step (pul, int, lin_int, hyper_time, cos2D_ampl, xs)

        if (ladj .and. lmute)         call mutter1( tp,slope0,slopep, t0,dt,offset, data(:,i2))

        stat = nnnmo_lop (ladj,.false.,modl(:,i2), data(:,i2))

        if ((.not. ladj) .and. lmute) call mutter1( tp,slope0,slopep, t0,dt,offset, data(:,i2))
     end do

     if (ladj) then
        call sep_write (modl)
     else
        call sep_write (data)
     end if
  end do
  call mutter_close ()
  call nnnmo_close ()

  deallocate (modl, data, slowness)

  call exit (0)
end program Coffnmo


