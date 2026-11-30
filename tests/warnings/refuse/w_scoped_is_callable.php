<?php
class N1 { static function n() { return static::class; } }
class N2 extends N1 { static function m() { var_dump(is_callable('parent::n')); } }
N2::m();
