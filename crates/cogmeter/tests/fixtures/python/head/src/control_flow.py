# Every construct that branches, loops or nests.


def branches(order):
    if order.paid:
        one()
    elif order.held:
        two()
    else:
        three()


def cases(state):
    match state:
        case State.NEW:
            start()
        case State.DONE | State.FAILED if state.final:
            if retry():
                again()
        case _:
            skip()


def loops(queue):
    while queue.busy():
        wait()

    for job in queue:
        run(job)
    else:
        drain(queue)


# A conditional expression is a branch; `not` is free.
def short(order):
    if not order.free:
        return full(order) if order.paid else part(order)

    return 0


def guarded(path):
    try:
        read(path)
    except OSError as error:
        report(error)
    finally:
        close(path)

    raise ConfigError(path)


# `with` opens no branch: what it holds stays at the same depth.
def managed(path):
    with open(path) as file:
        return parse(file)
