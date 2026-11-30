<?php
class N1 { static function n() { return static::class; } }
class N2 extends N1 { static function m() { $g = 'parent::n'; echo $g(), "\n"; } } // refused here
N2::m();
