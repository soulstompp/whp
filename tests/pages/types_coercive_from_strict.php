<?php declare(strict_types=1);
require __DIR__ . '/inc/types_strict_defs_inc.php'; require __DIR__ . '/inc/types_coercive_defs_inc.php';
// t() unwrapped: each case catches its own throw
echo "1: "; try { var_dump(cd_i("5")); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "2: "; try { var_dump(cd_r()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "3: "; try { var_dump(cd_call_sd()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "4: "; try { var_dump(cd_strlen()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
// 5: milestone 8's, in types_coercive_from_strict_m8.php
// 6: milestone 8's, in types_coercive_from_strict_m8.php
echo "7: "; try { var_dump(sd_call_cd()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
echo "8: "; try { var_dump(sd_r()); } catch (TypeError $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
