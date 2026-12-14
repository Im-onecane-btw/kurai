#define POLKIT_AGENT_I_KNOW_API_IS_SUBJECT_TO_CHANGE
#include <polkitagent/polkitagent.h>
#include <gtk/gtk.h>
#include <pwd.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

typedef struct {
    PolkitAgentListener parent;
    GtkWidget *window, *message, *identity, *prompt, *entry, *info, *submit;
    PolkitAgentSession *session;
    PolkitIdentity *user;
    GCancellable *cancellable;
    GTask *task;
    gchar *cookie;
    gulong cancel_id;
    gboolean completed, cancelling;
} KuraiAgent;
typedef struct { PolkitAgentListenerClass parent; } KuraiAgentClass;

G_DEFINE_TYPE(KuraiAgent, kurai_agent, POLKIT_AGENT_TYPE_LISTENER)

static gchar *setting(const gchar *key) {
    const gchar *base = g_get_user_config_dir();
    gchar *path = g_build_filename(base, "kurai", "settings.json", NULL);
    gchar *json = NULL, *value = NULL;
    gsize len = 0;
    if (g_file_get_contents(path, &json, &len, NULL) && len < 1024 * 1024) {
        gchar *pattern = g_strdup_printf("\\\"%s\\\"\\s*:\\s*\\\"([^\\\"]*)\\\"", key);
        GRegex *re = g_regex_new(pattern, 0, 0, NULL);
        GMatchInfo *match = NULL;
        if (re && g_regex_match(re, json, 0, &match)) value = g_match_info_fetch(match, 1);
        if (match) g_match_info_free(match);
        if (re) g_regex_unref(re);
        g_free(pattern);
    }
    g_free(json);
    g_free(path);
    return value;
}

static gchar *theme_accent(void) {
    gchar *accent = setting("accent");
    const gchar *presets[][2] = {{"blood", "#c4161c"}, {"ash", "#a8a29c"}, {"sakura", "#d9577c"}, {"amber", "#d98e1f"}, {"venom", "#5fae34"}, {"ice", "#3a9fd0"}, {"dusk", "#8a5cf0"}, {"mint", "#3fb68b"}, {"rose", "#e05a7a"}};
    if (accent && strlen(accent) == 7 && accent[0] == '#') {
        for (int i = 1; i < 7; i++) if (!g_ascii_isxdigit(accent[i])) { g_clear_pointer(&accent, g_free); break; }
        if (accent) return accent;
    }
    g_free(accent);
    gchar *palette = setting("palette");
    for (guint i = 0; palette && i < G_N_ELEMENTS(presets); i++) {
        if (g_strcmp0(palette, presets[i][0]) == 0) {
            g_free(palette);
            return g_strdup(presets[i][1]);
        }
    }
    g_free(palette);
    return g_strdup("#c4161c");
}

static gchar *theme_font(void) {
    gchar *font = setting("fontShell");
    if (!font || !*font) { g_free(font); return g_strdup("monospace"); }
    for (gchar *p = font; *p; p++) if (!(g_ascii_isalnum(*p) || *p == ' ' || *p == '-')) *p = ' ';
    return font;
}

static void finish(KuraiAgent *a, gboolean ok) {
    if (!a->task) return;
    if (a->cancel_id && a->cancellable) g_cancellable_disconnect(a->cancellable, a->cancel_id);
    a->cancel_id = 0;
    if (a->cancellable) g_clear_object(&a->cancellable);
    g_task_return_boolean(a->task, ok);
    g_clear_object(&a->task);
}

static void close_window(KuraiAgent *a) {
    if (a->window) gtk_widget_destroy(a->window);
    a->window = a->message = a->identity = a->prompt = a->entry = a->info = a->submit = NULL;
    g_clear_object(&a->session);
    g_clear_object(&a->user);
    g_clear_pointer(&a->cookie, g_free);
    a->completed = a->cancelling = FALSE;
}

static void cancel_session(GCancellable *c, gpointer data) {
    (void)c;
    KuraiAgent *a = data;
    if (!a->task) return;
    a->cancelling = TRUE;
    if (a->session) polkit_agent_session_cancel(a->session);
    else { close_window(a); finish(a, FALSE); }
}

static void session_request(PolkitAgentSession *s, const gchar *prompt, gboolean echo, KuraiAgent *a) {
    (void)s;
    if (!a->window) return;
    gtk_label_set_text(GTK_LABEL(a->prompt), prompt);
    gtk_entry_set_visibility(GTK_ENTRY(a->entry), echo);
    gtk_entry_set_text(GTK_ENTRY(a->entry), "");
    gtk_widget_show(a->prompt);
    gtk_widget_show(a->entry);
    gtk_widget_set_sensitive(a->submit, TRUE);
    gtk_widget_grab_focus(a->entry);
}

static void session_info(PolkitAgentSession *s, const gchar *text, KuraiAgent *a) {
    (void)s;
    if (a->info) { gtk_label_set_text(GTK_LABEL(a->info), text); gtk_widget_show(a->info); }
}

static void session_error(PolkitAgentSession *s, const gchar *text, KuraiAgent *a) {
    (void)s;
    if (a->info) { gtk_label_set_text(GTK_LABEL(a->info), text); gtk_widget_show(a->info); }
}

static void session_done(PolkitAgentSession *s, gboolean gained, KuraiAgent *a) {
    (void)s;
    g_clear_object(&a->session);
    if (a->cancelling || !gained) {
        if (a->cancelling) {
            close_window(a);
            finish(a, FALSE);
        } else if (a->info && a->submit) {
            a->completed = TRUE;
            gtk_label_set_text(GTK_LABEL(a->info), "Authentication failed. Try again.");
            gtk_widget_show(a->info);
            gtk_button_set_label(GTK_BUTTON(a->submit), "Retry");
            gtk_widget_set_sensitive(a->submit, TRUE);
            gtk_entry_set_text(GTK_ENTRY(a->entry), "");
            gtk_widget_grab_focus(a->entry);
        } else {
            close_window(a);
            finish(a, FALSE);
        }
        return;
    }
    close_window(a);
    finish(a, TRUE);
}

static void start_session(KuraiAgent *a) {
    if (!a->task || !a->user) return;
    a->completed = FALSE;
    a->session = polkit_agent_session_new(a->user, a->cookie);
    g_signal_connect(a->session, "request", G_CALLBACK(session_request), a);
    g_signal_connect(a->session, "show-info", G_CALLBACK(session_info), a);
    g_signal_connect(a->session, "show-error", G_CALLBACK(session_error), a);
    g_signal_connect(a->session, "completed", G_CALLBACK(session_done), a);
    gtk_button_set_label(GTK_BUTTON(a->submit), "Authenticate");
    gtk_widget_set_sensitive(a->submit, FALSE);
    gtk_label_set_text(GTK_LABEL(a->info), "");
    gtk_widget_hide(a->info);
    polkit_agent_session_initiate(a->session);
}

static void respond(GtkWidget *widget, KuraiAgent *a) {
    (void)widget;
    if (!a->task) return;
    if (a->completed) { start_session(a); return; }
    if (!a->session) return;
    gchar *text = gtk_editable_get_chars(GTK_EDITABLE(a->entry), 0, -1);
    gtk_entry_set_text(GTK_ENTRY(a->entry), "");
    gtk_widget_set_sensitive(a->submit, FALSE);
    polkit_agent_session_response(a->session, text);
    explicit_bzero(text, strlen(text));
    g_free(text);
}

static gboolean delete_window(GtkWidget *widget, GdkEvent *event, KuraiAgent *a) {
    (void)widget; (void)event;
    if (a->session) {
        a->cancelling = TRUE;
        polkit_agent_session_cancel(a->session);
    } else {
        close_window(a);
        finish(a, FALSE);
    }
    return TRUE;
}

static void cancel_clicked(GtkButton *button, KuraiAgent *a) {
    (void)button;
    delete_window(a->window, NULL, a);
}

static gchar *identity_name(PolkitIdentity *identity) {
    if (POLKIT_IS_UNIX_USER(identity)) {
        struct passwd *pw = getpwuid(polkit_unix_user_get_uid(POLKIT_UNIX_USER(identity)));
        if (pw && pw->pw_name) return g_strdup(pw->pw_name);
    }
    return polkit_identity_to_string(identity);
}

static void show_auth(KuraiAgent *a, const gchar *message) {
    GtkWidget *box, *tag, *buttons, *cancel;
    a->window = gtk_window_new(GTK_WINDOW_TOPLEVEL);
    gtk_window_set_title(GTK_WINDOW(a->window), "Kurai Authentication");
    gtk_window_set_default_size(GTK_WINDOW(a->window), 420, 0);
    gtk_window_set_resizable(GTK_WINDOW(a->window), FALSE);
    gtk_window_set_modal(GTK_WINDOW(a->window), TRUE);
    gtk_window_set_keep_above(GTK_WINDOW(a->window), TRUE);
    gtk_window_set_skip_taskbar_hint(GTK_WINDOW(a->window), TRUE);
    gtk_window_set_position(GTK_WINDOW(a->window), GTK_WIN_POS_CENTER_ALWAYS);
    gtk_container_set_border_width(GTK_CONTAINER(a->window), 16);
    gtk_widget_set_name(a->window, "kurai-auth");
    box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 8);
    gtk_container_add(GTK_CONTAINER(a->window), box);
    tag = gtk_label_new("KURAI // AUTH");
    gtk_widget_set_name(tag, "kurai-tag");
    gtk_widget_set_halign(tag, GTK_ALIGN_START);
    gtk_box_pack_start(GTK_BOX(box), tag, FALSE, FALSE, 0);
    a->message = gtk_label_new(message && *message ? message : "Authentication is required for this action.");
    gtk_label_set_line_wrap(GTK_LABEL(a->message), TRUE);
    gtk_label_set_xalign(GTK_LABEL(a->message), 0.0);
    gtk_box_pack_start(GTK_BOX(box), a->message, FALSE, FALSE, 2);
    gchar *who = identity_name(a->user);
    a->identity = gtk_label_new(who);
    g_free(who);
    gtk_widget_set_halign(a->identity, GTK_ALIGN_START);
    gtk_box_pack_start(GTK_BOX(box), a->identity, FALSE, FALSE, 0);
    a->prompt = gtk_label_new("Password:");
    gtk_widget_set_halign(a->prompt, GTK_ALIGN_START);
    gtk_box_pack_start(GTK_BOX(box), a->prompt, FALSE, FALSE, 0);
    a->entry = gtk_entry_new();
    gtk_entry_set_visibility(GTK_ENTRY(a->entry), FALSE);
    gtk_entry_set_invisible_char(GTK_ENTRY(a->entry), 0x2022);
    gtk_entry_set_activates_default(GTK_ENTRY(a->entry), TRUE);
    gtk_box_pack_start(GTK_BOX(box), a->entry, FALSE, FALSE, 0);
    a->info = gtk_label_new("");
    gtk_label_set_line_wrap(GTK_LABEL(a->info), TRUE);
    gtk_widget_set_halign(a->info, GTK_ALIGN_START);
    gtk_box_pack_start(GTK_BOX(box), a->info, FALSE, FALSE, 0);
    buttons = gtk_button_box_new(GTK_ORIENTATION_HORIZONTAL);
    gtk_button_box_set_layout(GTK_BUTTON_BOX(buttons), GTK_BUTTONBOX_END);
    gtk_box_pack_start(GTK_BOX(box), buttons, FALSE, FALSE, 4);
    cancel = gtk_button_new_with_label("Cancel");
    a->submit = gtk_button_new_with_label("Authenticate");
    gtk_style_context_add_class(gtk_widget_get_style_context(a->submit), "suggested-action");
    gtk_container_add(GTK_CONTAINER(buttons), cancel);
    gtk_container_add(GTK_CONTAINER(buttons), a->submit);
    gtk_widget_set_sensitive(a->submit, FALSE);
    gtk_widget_set_can_default(a->submit, TRUE);
    gtk_window_set_default(GTK_WINDOW(a->window), a->submit);
    g_signal_connect(a->submit, "clicked", G_CALLBACK(respond), a);
    g_signal_connect(a->entry, "activate", G_CALLBACK(respond), a);
    g_signal_connect(cancel, "clicked", G_CALLBACK(cancel_clicked), a);
    g_signal_connect(a->window, "delete-event", G_CALLBACK(delete_window), a);
    gtk_widget_show_all(a->window);
    gtk_widget_hide(a->info);
    gtk_widget_grab_focus(a->entry);
}

static void begin_auth(PolkitAgentListener *listener, const gchar *action_id,
                       const gchar *message, const gchar *icon, PolkitDetails *details,
                       const gchar *cookie, GList *identities, GCancellable *cancel,
                       GAsyncReadyCallback callback, gpointer data) {
    (void)action_id; (void)icon; (void)details;
    KuraiAgent *a = (KuraiAgent *)listener;
    if (!identities) {
        GTask *task = g_task_new(listener, cancel, callback, data);
        g_task_return_new_error(task, G_IO_ERROR, G_IO_ERROR_FAILED, "No authentication identities provided");
        g_object_unref(task);
        return;
    }
    a->task = g_task_new(listener, cancel, callback, data);
    a->cancellable = cancel ? g_object_ref(cancel) : NULL;
    a->user = g_object_ref(identities->data);
    a->cookie = g_strdup(cookie);
    show_auth(a, message);
    if (cancel) a->cancel_id = g_cancellable_connect(cancel, G_CALLBACK(cancel_session), a, NULL);
    start_session(a);
}

static gboolean finish_auth(PolkitAgentListener *listener, GAsyncResult *res, GError **error) {
    (void)listener;
    return g_task_propagate_boolean(G_TASK(res), error);
}

static void kurai_agent_class_init(KuraiAgentClass *klass) {
    PolkitAgentListenerClass *listener = POLKIT_AGENT_LISTENER_CLASS(klass);
    listener->initiate_authentication = begin_auth;
    listener->initiate_authentication_finish = finish_auth;
}
static void kurai_agent_init(KuraiAgent *a) { (void)a; }

int main(int argc, char **argv) {
    GError *error = NULL;
    gtk_init(&argc, &argv);
    GtkCssProvider *css = gtk_css_provider_new();
    gchar *accent = theme_accent();
    gchar *font = theme_font();
    gchar *style = g_strdup_printf(
        "window#kurai-auth { background: #101010; color: #eee8e0; border: 2px solid %s; border-radius: 0; } "
        "label { color: #eee8e0; font-family: \"%s\"; font-size: 12px; } "
        "label#kurai-tag { color: %s; font-size: 11px; font-weight: bold; } "
        "entry { min-height: 28px; background: #080808; color: #fff; border: 2px solid #716866; border-radius: 0; padding: 5px 7px; font-family: \"%s\"; box-shadow: none; } "
        "entry:focus { border-color: %s; outline-color: %s; outline-style: solid; outline-width: 1px; box-shadow: none; } "
        "button { background: #261b1b; background-image: none; color: #fff; border: 2px solid #716866; border-radius: 0; padding: 5px 10px; font-family: \"%s\"; box-shadow: none; } "
        "button:focus, button:hover { border-color: %s; background: #321e20; background-image: none; outline: none; box-shadow: none; } "
        "button.suggested-action { background: %s; border-color: %s; color: #fff; }",
        accent, font, accent, font, accent, accent, font, accent, accent, accent);
    gtk_css_provider_load_from_data(css, style, -1, NULL);
    g_free(style); g_free(font); g_free(accent);
    gtk_style_context_add_provider_for_screen(gdk_screen_get_default(), GTK_STYLE_PROVIDER(css), GTK_STYLE_PROVIDER_PRIORITY_APPLICATION);
    g_object_unref(css);

    PolkitSubject *subject = polkit_unix_session_new_for_process_sync(getpid(), NULL, &error);
    if (!subject) { g_printerr("kurai-polkit-agent: session: %s\n", error->message); g_error_free(error); return 1; }
    KuraiAgent *agent = g_object_new(kurai_agent_get_type(), NULL);
    gpointer registration = polkit_agent_listener_register(POLKIT_AGENT_LISTENER(agent), POLKIT_AGENT_REGISTER_FLAGS_NONE, subject, NULL, NULL, &error);
    g_object_unref(subject);
    if (!registration) { g_printerr("kurai-polkit-agent: register: %s\n", error->message); g_error_free(error); g_object_unref(agent); return 1; }
    gtk_main();
    polkit_agent_listener_unregister(registration);
    g_object_unref(agent);
    return 0;
}
