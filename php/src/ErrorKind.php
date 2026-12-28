<?php

declare(strict_types=1);

namespace RiceMath\PlatesShells;

/** The kind of an error. The numbers are the kinds of the C library. */
enum ErrorKind: int
{
    case LibraryNotLoaded = -1;
    case InvalidInput = 1;
    case NullPointer = 2;
    case Panic = 3;
    case UnknownError = 4;
    case BadStdDev = 5;
    case BadCorrelation = 6;
    case Unavailable = 7;
}
