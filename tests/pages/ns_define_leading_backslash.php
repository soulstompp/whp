<?php
namespace A;
echo "1: "; var_dump(define('\A\K', 1));
echo "2: "; var_dump(defined('A\K'), defined('\A\K'));
echo "4: "; try { echo \A\K; } catch (\Error $e) { echo $e->getMessage(); } echo "\n";
echo "5: "; try { echo constant('\A\K'); } catch (\Error $e) { echo $e->getMessage(); } echo "\n";
echo "6: "; var_dump(define('\G', 2), defined('G'), defined('\G'));
echo "7: "; try { echo \G; } catch (\Error $e) { echo $e->getMessage(); } echo "\n";
echo "8: "; try { echo constant('\G'); } catch (\Error $e) { echo $e->getMessage(); } echo "\n";
const M = 3;
echo "9: "; var_dump(defined('\A\M'), constant('\A\M'));
