<?php
class N1 { static function n() { return static::class; } }
class N2 extends N1 {
    static function n() { return 'own ' . static::class; }
    static function m() {
        echo call_user_func('parent::n'), "\n";
        echo call_user_func('self::n'), "\n";
        echo call_user_func('static::n'), "\n";
        echo call_user_func(['parent', 'n']), "\n";
        echo call_user_func_array('parent::n', []), "\n";
        echo call_user_func('Parent::n'), "\n";
        echo call_user_func(['SELF', 'n']), "\n";
        echo @call_user_func('parent::n'), "\n";
    }
}
class N3 extends N2 {}
N2::m();
N3::m();
echo "end\n";
