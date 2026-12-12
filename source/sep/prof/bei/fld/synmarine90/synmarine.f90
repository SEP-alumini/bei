program Synmarine
  ! Synthetic marine data tape movie generation
  use sep
  use random_mod

  implicit none
  integer                              :: nt, nh, ny, nz, it, iy, ih, is, iz
  real, dimension (:,:,:), allocatable :: data
  real, dimension (:,:),   allocatable :: refl
  real, dimension (:),     allocatable :: depth
  real                                 :: layer

  call sep_init ()
  call from_par ("nt",nt,250)
  call from_par ("nh",nh,48)
  call from_par ("ny",ny,10)
  call from_par ("nz",nz,25)

  call to_history ("n1",nt)
  call to_history ("n2",nh)
  call to_history ("n3",ny)
  call to_history ("esize",4)
  call sep_close ()

  allocate (data (nt,nh,ny), refl (nz,ny), depth (nz))

  call random_init (1992)
  do iz= 1, nz  
     call random (layer)
     depth (iz) = layer*nt           
     call random (layer, 2.)  
     call random (refl(iz,:))
     refl(iz,:) = (refl(iz,:)+ 1.)*layer
  end do

  data = 0.
  do is= 1, ny                                     ! shots
     do ih= 1, nh                                  ! down cable h = (g-s)/2
        do iz= 1, nz                               ! Add hyperbola for each layer
           iy = (ny-is)+(ih-1)                     ! y = midpoint
           iy = 1 + (iy-ny*(iy/ny))                ! periodic with midpoint
           it = 1 + sqrt( depth(iz)**2 + 25.*(ih-1)**2 )   
           if (it <= nt) data(it,ih,is) = data(it,ih,is) + refl(iz,iy)
        end do
     end do
  end do
  call sep_write (data)

  deallocate (data, refl, depth)
  call exit (0)
end program Synmarine

