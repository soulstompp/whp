<?php
interface I { const X = UNDEF_A; }
class P { public static $s = UNDEF_B; } // refused here
class C extends P implements I {}
new C;
