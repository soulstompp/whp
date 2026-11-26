<?php
namespace A;
use B\BC as Z;
class C {}
include __DIR__ . '/inc/declares_a_z.php';
echo "1: ", Z::class, " ", get_class(new \A\Z), " (another file may declare A\\Z under main's alias)\n";
include __DIR__ . '/inc/uses_c_over_main.php';
echo "2: ", C::class, " (another file may import X\\C as C though main declares A\\C)\n";
