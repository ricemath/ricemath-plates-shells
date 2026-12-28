<?php

declare(strict_types=1);

// Loads the classes of the package. Composer runs this file through "autoload.files".
foreach (['ErrorKind', 'PlatesException', 'Types', 'Results', 'Native', 'PlatesShells'] as $file) {
    require_once __DIR__ . '/' . $file . '.php';
}
