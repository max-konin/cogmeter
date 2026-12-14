# A lambda outside a function is named by the code it is written in.

app.add_url_rule("/users", view_func=lambda: list_users())

signal.connect(lambda sender: handle(sender))

on_error = lambda error: report(error)
