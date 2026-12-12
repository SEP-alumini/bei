program Stack0
  ! simple stack and its conjugate.
  ! nearest neighbor interpolation.
  !
  ! < in.H Main {boxmo,trimo}=1 vel=1.5 adj=0 [n2=] > out.H
  !
  !	adj=1 is modeling.
  !	adj=0 is stacking
  !%
  use sep
  use nnnmo
  use aanmo
  use mo_mod
  use interp

  implicit none
  integer                            :: it, nt, nx, nv, adj, inv, stat, ix
  logical                            :: ladj, boxmo, trimo, pul = .true.
  real                               :: vel, antialias, o1, o2, d1, d2
  real, dimension (:,:), allocatable :: gather
  real, dimension (:),   allocatable :: stack
  real, dimension (1)                :: slow

  call sep_init ()
  call from_history (nt)
  call from_par ("adj",adj,0) ; ladj = (adj /= 0)
  call from_par ("inv",inv,0)

  if (adj==inv) then
     call from_history ("n2",nv)
     call from_par ("n2",nx,15)
     call to_history ("n2",nx)
  else 
     call from_history ("n2",nx)
     call from_par ("n2",nv,1)
     call to_history ("n2",nv)
  end if

  call from_history ("o1",o1) ; call from_history ("d1",d1)
  call from_history ("o2",o2) ; call from_history ("d2",d2)

  call from_par ("vel", vel, 1.5)
  call from_par ("antialias", antialias, 1.)

  boxmo = exist_file ("boxmo0") .or. exist_file ("boxmo1")
  trimo = exist_file ("trimo0") .or. exist_file ("trimo1")
  if (.not. boxmo .and. .not. trimo)  call erexit('Main: task not recognized')
  call sep_close()

  allocate (gather(nt,nx), stack(nt))

  if (ladj) then
     call sep_read (gather) ; stack = 0.
  else
     call sep_read (stack) ; gather = 0.
  end if

  if (boxmo) then
     call aanmo_init (o1, o1, d1, nt, 2)
  else
     call aanmo_init (o1, o1, d1, nt, 3)
  end if

!  if (boxmo) then
!     call nnnmo_init (o1, o1, d1, nt)
!  else
!     call nnnmo_init (o1, o1, d1, nt)
!  end if

  do ix = 1, nx
     slow = (o2 + d2 * (ix - 1))/vel
     call aanmo_step (pul, hyper_time, cos2D_ampl, slow, hyper_slope, antialias, d2)
     stat = aanmo_lop (ladj,.true.,stack, gather (:,ix))
!     call nnnmo_step (pul, 2, lin_int, hyper_time, cos2D_ampl, slow)
!     stat = nnnmo_lop (ladj,.true.,stack, gather (:,ix))
  end do
  call aanmo_close ()
!  call nnnmo_close ()

  if (ladj) then
     call sep_write (stack)
  else
     call sep_write (gather)
  end if

  deallocate (gather, stack)
  call exit (0)

end program Stack0
