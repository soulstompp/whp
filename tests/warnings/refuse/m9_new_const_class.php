<?php
interface I {
    const C = 2;
}
class P implements I {
    const c1 = D::hello; // refused here
}
class C extends P {}
echo I::C, "\n";
$a = new C();
