//! Internationalization (i18n) supporting English (EN), Português (PT),
//! Español (ES), and Français (FR) with automatic system locale detection.

use std::env;

use x3_core::{AppLanguage, ConnectionMode, KeyFireAction, PhysicalButton, PollingRate};

/// Concrete resolved UI language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Pt,
    Es,
    Fr,
}

impl Lang {
    /// Resolve [`AppLanguage`] into a concrete [`Lang`] (inspecting `LC_ALL` / `LC_MESSAGES` / `LANG` for `System`).
    pub fn resolve(pref: AppLanguage) -> Self {
        match pref {
            AppLanguage::En => Self::En,
            AppLanguage::Pt => Self::Pt,
            AppLanguage::Es => Self::Es,
            AppLanguage::Fr => Self::Fr,
            AppLanguage::System => Self::detect_system(),
        }
    }

    fn detect_system() -> Self {
        for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(val) = env::var(var) {
                let lower = val.to_ascii_lowercase();
                if lower.starts_with("pt") {
                    return Self::Pt;
                } else if lower.starts_with("es") {
                    return Self::Es;
                } else if lower.starts_with("fr") {
                    return Self::Fr;
                } else if !lower.is_empty() && lower != "c" && lower != "posix" {
                    return Self::En;
                }
            }
        }
        Self::En
    }

    #[inline]
    pub fn pick(self, en: &'static str, pt: &'static str, es: &'static str, fr: &'static str) -> &'static str {
        match self {
            Self::En => en,
            Self::Pt => pt,
            Self::Es => es,
            Self::Fr => fr,
        }
    }

    // =========================================================================
    // Tab Titles
    // =========================================================================
    pub fn tab_performance(self) -> &'static str {
        self.pick("Performance", "Desempenho", "Rendimiento", "Performances")
    }
    pub fn tab_buttons(self) -> &'static str {
        self.pick("Buttons", "Botões", "Botones", "Boutons")
    }
    pub fn tab_macros(self) -> &'static str {
        self.pick("Macros", "Macros", "Macros", "Macros")
    }
    pub fn tab_power(self) -> &'static str {
        self.pick("Power", "Energia", "Energía", "Alimentation")
    }
    pub fn tab_settings(self) -> &'static str {
        self.pick("Settings", "Opções", "Ajustes", "Paramètres")
    }

    // =========================================================================
    // Window Header, Banner, Toasts & Tray
    // =========================================================================
    pub fn apply(self) -> &'static str {
        self.pick("Apply", "Aplicar", "Aplicar", "Appliquer")
    }
    pub fn applying(self) -> &'static str {
        self.pick("Applying...", "Aplicando...", "Aplicando...", "Application...")
    }
    pub fn cancel_changes(self) -> &'static str {
        self.pick("Cancel", "Cancelar", "Cancelar", "Annuler")
    }
    pub fn unsaved_prompt(self) -> &'static str {
        self.pick(
            "You have unsaved changes. Apply?",
            "Você tem opções não salvas. Aplicar?",
            "Tienes cambios sin guardar. ¿Aplicar?",
            "Vous avez des modifications non enregistrées. Appliquer ?",
        )
    }
    pub fn toast_discarded(self) -> &'static str {
        self.pick(
            "Unsaved changes discarded",
            "Alterações descartadas",
            "Cambios descartados",
            "Modifications annulées",
        )
    }
    pub fn apply_tooltip(self) -> &'static str {
        self.pick(
            "Write modified mouse settings to the Attack Shark X3",
            "Gravar alterações do mouse no Attack Shark X3",
            "Guardar cambios del ratón en el Attack Shark X3",
            "Enregistrer les modifications dans l'Attack Shark X3",
        )
    }
    pub fn reset_tooltip(self) -> &'static str {
        self.pick(
            "Reset active profile to factory defaults",
            "Restaurar perfil ativo para o padrão de fábrica",
            "Restablecer perfil activo a valores de fábrica",
            "Réinitialiser le profil actif par défaut",
        )
    }
    pub fn reconnect(self) -> &'static str {
        self.pick("Reconnect", "Reconectar", "Reconectar", "Reconnecter")
    }
    pub fn disconnected(self) -> &'static str {
        self.pick("Disconnected", "Desconectado", "Desconectado", "Déconnecté")
    }
    pub fn banner_disconnected(self) -> &'static str {
        self.pick(
            "Attack Shark X3 not detected — connect via USB-C or 2.4 GHz dongle",
            "Attack Shark X3 não detectado — conecte via USB-C ou dongle 2.4 GHz",
            "Attack Shark X3 no detectado — conecta vía USB-C o dongle 2.4 GHz",
            "Attack Shark X3 introuvable — connectez en USB-C ou dongle 2.4 GHz",
        )
    }
    pub fn banner_sleeping(self) -> &'static str {
        self.pick(
            "Mouse is asleep — move or click it before applying settings",
            "Mouse em repouso — mova ou clique antes de aplicar configurações",
            "Ratón en suspensión — muévelo o haz clic antes de aplicar",
            "Souris en veille — bougez-la ou cliquez avant d'appliquer",
        )
    }
    pub fn sleeping_status(self) -> &'static str {
        self.pick("2.4 GHz · Sleeping", "2.4 GHz · Em repouso", "2.4 GHz · En reposo", "2.4 GHz · En veille")
    }
    pub fn connected_label(self) -> &'static str {
        self.pick("Connected", "Conectado", "Conectado", "Connecté")
    }
    pub fn mode_label(self, mode: ConnectionMode) -> &'static str {
        match mode {
            ConnectionMode::Wired => self.pick("Wired USB", "USB com fio", "USB con cable", "USB filaire"),
            ConnectionMode::Wireless24G => self.pick("2.4 GHz Wireless", "Sem fio 2.4 GHz", "Inalámbrico 2.4 GHz", "Sans fil 2.4 GHz"),
        }
    }
    pub fn awake_word(self) -> &'static str {
        self.pick("Awake", "Ativo", "Activo", "Actif")
    }
    pub fn sleeping_word(self) -> &'static str {
        self.pick("Sleeping", "Em repouso", "En reposo", "En veille")
    }
    pub fn battery_word(self) -> &'static str {
        self.pick("Battery", "Bateria", "Batería", "Batterie")
    }
    pub fn battery_charging(self) -> &'static str {
        self.pick(
            "Battery - Charging (Wired)",
            "Bateria - Carregando (USB)",
            "Batería - Cargando (USB)",
            "Batterie - En charge (USB)",
        )
    }
    pub fn battery_sleeping(self) -> &'static str {
        self.pick(
            "Battery - Sleeping",
            "Bateria - Em repouso",
            "Batería - En reposo",
            "Batterie - En veille",
        )
    }
    pub fn battery_reading(self) -> &'static str {
        self.pick(
            "Battery - Reading...",
            "Bateria - Lendo...",
            "Batería - Leyendo...",
            "Batterie - Lecture...",
        )
    }
    pub fn tray_disconnected(self) -> &'static str {
        self.pick(
            "Attack Shark X3 - Disconnected",
            "Attack Shark X3 - Desconectado",
            "Attack Shark X3 - Desconectado",
            "Attack Shark X3 - Déconnecté",
        )
    }
    pub fn tray_open(self) -> &'static str {
        self.pick(
            "Open Attack Shark X3",
            "Abrir Attack Shark X3",
            "Abrir Attack Shark X3",
            "Ouvrir Attack Shark X3",
        )
    }
    pub fn tray_quit(self) -> &'static str {
        self.pick("Quit", "Sair", "Salir", "Quitter")
    }
    pub fn toast_no_changes(self) -> &'static str {
        self.pick(
            "No mouse settings changed",
            "Nenhuma configuração do mouse foi alterada",
            "No hay cambios en el ratón",
            "Aucun paramètre de la souris modifié",
        )
    }
    pub fn toast_applied_prefix(self) -> &'static str {
        self.pick(
            "Applied settings via",
            "Configurações aplicadas via",
            "Configuración aplicada vía",
            "Paramètres appliqués via",
        )
    }
    pub fn toast_connected_via(self) -> &'static str {
        self.pick("Connected via", "Conectado via", "Conectado vía", "Connecté via")
    }
    pub fn toast_no_device_saved_local(self) -> &'static str {
        self.pick(
            "No Attack Shark X3 connected (saved locally only)",
            "Nenhum Attack Shark X3 conectado (salvo apenas localmente)",
            "Ningún Attack Shark X3 conectado (guardado solo localmente)",
            "Aucun Attack Shark X3 connecté (enregistré localement)",
        )
    }
    pub fn toast_reset(self) -> &'static str {
        self.pick(
            "Profile reset to defaults — click Apply to sync to mouse",
            "Perfil restaurado ao padrão — clique em Aplicar para gravar no mouse",
            "Perfil restablecido — haz clic en Aplicar para sincronizar",
            "Profil réinitialisé — cliquez sur Appliquer pour synchroniser",
        )
    }

    // =========================================================================
    // Performance Page
    // =========================================================================
    pub fn perf_sensor_group(self) -> &'static str {
        self.pick("Sensor & Polling", "Sensor e Polling", "Sensor y Polling", "Capteur et Polling")
    }
    pub fn perf_sensor_desc(self) -> &'static str {
        self.pick(
            "PAW3395 sensor parameters and USB / 2.4 GHz report rate",
            "Parâmetros do sensor PAW3395 e taxa de atualização USB / 2.4 GHz",
            "Parámetros del sensor PAW3395 y tasa de sondeo USB / 2.4 GHz",
            "Paramètres du capteur PAW3395 et fréquence USB / 2.4 GHz",
        )
    }
    pub fn polling_rate(self) -> &'static str {
        self.pick("Polling Rate", "Taxa de Polling", "Tasa de sondeo", "Fréquence de rapport")
    }
    pub fn polling_rate_sub(self) -> &'static str {
        self.pick(
            "USB & 2.4 GHz report frequency",
            "Frequência de envio USB e 2.4 GHz",
            "Frecuencia de envío USB y 2.4 GHz",
            "Fréquence d'envoi USB et 2.4 GHz",
        )
    }
    pub fn polling_label(self, rate: PollingRate) -> &'static str {
        match rate {
            PollingRate::Hz125 => self.pick(
                "125 Hz (Power Saving)",
                "125 Hz (Economia)",
                "125 Hz (Ahorro)",
                "125 Hz (Économie)",
            ),
            PollingRate::Hz250 => self.pick(
                "250 Hz (Office)",
                "250 Hz (Escritório)",
                "250 Hz (Oficina)",
                "250 Hz (Bureau)",
            ),
            PollingRate::Hz500 => self.pick("500 Hz (Gaming)", "500 Hz (Jogos)", "500 Hz (Juegos)", "500 Hz (Jeu)"),
            PollingRate::Hz1000 => self.pick("1000 Hz (E-Sports)", "1000 Hz (E-Sports)", "1000 Hz (E-Sports)", "1000 Hz (E-Sports)"),
        }
    }
    pub fn lod_title(self) -> &'static str {
        self.pick("Lift-Off Distance (LOD)", "Distância de Lift-Off (LOD)", "Distancia de elevación (LOD)", "Distance de soulèvement (LOD)")
    }
    pub fn lod_sub(self) -> &'static str {
        self.pick(
            "Height at which the optical sensor stops tracking",
            "Altura em que o sensor óptico para de rastrear",
            "Altura a la que el sensor óptico deja de rastrear",
            "Hauteur à laquelle le capteur optique arrête le suivi",
        )
    }
    pub fn lod_1mm(self) -> &'static str {
        self.pick("1 mm (Low)", "1 mm (Baixo)", "1 mm (Bajo)", "1 mm (Bas)")
    }
    pub fn lod_2mm(self) -> &'static str {
        self.pick("2 mm (High)", "2 mm (Alto)", "2 mm (Alto)", "2 mm (Haut)")
    }
    pub fn debounce_title(self) -> &'static str {
        self.pick("Key Debounce Time (ms)", "Debounce dos Botões (ms)", "Tiempo de debounce (ms)", "Temps de rebond (ms)")
    }
    pub fn debounce_sub(self) -> &'static str {
        self.pick(
            "Filter switch chatter (4–50 ms in 2 ms steps)",
            "Filtrar duplo clique acidental (4–50 ms de 2 em 2 ms)",
            "Filtrar doble clic accidental (4–50 ms en pasos de 2 ms)",
            "Filtrer les doubles clics involontaires (4–50 ms par pas de 2 ms)",
        )
    }
    pub fn motion_sync(self) -> &'static str {
        "Motion Sync"
    }
    pub fn motion_sync_sub(self) -> &'static str {
        self.pick(
            "Synchronize sensor reads with USB polling intervals",
            "Sincronizar leituras do sensor com o intervalo de polling USB",
            "Sincronizar lecturas del sensor con los intervalos USB",
            "Synchroniser les lectures du capteur avec l'interrogation USB",
        )
    }
    pub fn ripple_control(self) -> &'static str {
        self.pick("Ripple Control", "Controle de Ripple", "Control de Ripple", "Contrôle de Ripple")
    }
    pub fn ripple_control_sub(self) -> &'static str {
        self.pick(
            "Smooth high-DPI micro-jitter",
            "Suavizar tremulações em DPI muito alto",
            "Suavizar vibraciones en DPI alto",
            "Lisser les micro-secousses à haut DPI",
        )
    }
    pub fn angle_snapping(self) -> &'static str {
        self.pick("Angle Snapping", "Ajuste de Ângulo (Angle Snap)", "Ajuste de ángulo (Angle Snap)", "Alignement d'angle (Angle Snap)")
    }
    pub fn angle_snapping_sub(self) -> &'static str {
        self.pick(
            "Straighten near-horizontal and near-vertical cursor lines",
            "Alinhar movimentos quase horizontais ou verticais",
            "Enderezar trazos casi horizontales o verticales",
            "Redresser les lignes presque horizontales ou verticales",
        )
    }
    pub fn dpi_stages_group(self) -> &'static str {
        self.pick("DPI Stages", "Estágios de DPI", "Niveles de DPI", "Niveaux de DPI")
    }
    pub fn dpi_stages_desc(self) -> &'static str {
        self.pick(
            "Configure up to 8 DPI presets (50–26,000 DPI in 50 DPI steps)",
            "Configure até 8 níveis de DPI (50–26.000 DPI de 50 em 50)",
            "Configura hasta 8 niveles de DPI (50–26.000 DPI en pasos de 50)",
            "Configurez jusqu'à 8 niveaux de DPI (50–26 000 DPI par pas de 50)",
        )
    }
    pub fn active_dpi_stage(self) -> &'static str {
        self.pick("Active DPI Stage", "Estágio de DPI Ativo", "Nivel de DPI activo", "Niveau de DPI actif")
    }
    pub fn active_dpi_stage_sub(self) -> &'static str {
        self.pick(
            "Stage selected immediately upon Apply",
            "Estágio ativado imediatamente ao clicar em Aplicar",
            "Nivel seleccionado al hacer clic en Aplicar",
            "Niveau activé immédiatement après Appliquer",
        )
    }
    pub fn stage_word(self) -> &'static str {
        self.pick("Stage", "Estágio", "Nivel", "Niveau")
    }
    pub fn enable_stage_tooltip(self) -> &'static str {
        self.pick(
            "Enable stage in DPI cycle",
            "Ativar estágio no ciclo de DPI",
            "Activar nivel en el ciclo de DPI",
            "Activer ce niveau dans le cycle DPI",
        )
    }

    // =========================================================================
    // Buttons Page
    // =========================================================================
    pub fn button_mapping_group(self) -> &'static str {
        self.pick("Button Mapping", "Mapeamento de Botões", "Asignación de botones", "Attribution des boutons")
    }
    pub fn button_mapping_desc(self) -> &'static str {
        self.pick(
            "Assign actions or macros to physical buttons and scroll wheel",
            "Atribua ações ou macros aos botões físicos e à rodinha",
            "Asigna acciones o macros a los botones físicos y la rueda",
            "Attribuez des actions ou des macros aux boutons et à la molette",
        )
    }
    pub fn firmware_slot(self, slot: u8) -> String {
        match self {
            Self::En => format!("Firmware slot {slot}"),
            Self::Pt => format!("Slot do firmware {slot}"),
            Self::Es => format!("Ranura de firmware {slot}"),
            Self::Fr => format!("Emplacement firmware {slot}"),
        }
    }
    pub fn physical_button_label(self, btn: PhysicalButton) -> &'static str {
        match btn {
            PhysicalButton::LeftClick => self.pick("Left Click", "Clique Esquerdo", "Clic izquierdo", "Clic gauche"),
            PhysicalButton::RightClick => self.pick("Right Click", "Clique Direito", "Clic derecho", "Clic droit"),
            PhysicalButton::MiddleClick => self.pick("Middle Click (Wheel)", "Clique do Meio (Scroll)", "Clic central (Rueda)", "Clic central (Molette)"),
            PhysicalButton::SideForward => self.pick("Side Forward (X2)", "Lateral Avançar (X2)", "Lateral Adelante (X2)", "Latéral Avancer (X2)"),
            PhysicalButton::SideBackward => self.pick("Side Backward (X1)", "Lateral Voltar (X1)", "Lateral Atrás (X1)", "Latéral Précédent (X1)"),
            PhysicalButton::DpiButton => self.pick("DPI Button (Bottom)", "Botão DPI (Inferior)", "Botón DPI (Inferior)", "Bouton DPI (Dessous)"),
            PhysicalButton::ScrollUp => self.pick("Scroll Up", "Rolar para Cima", "Desplazar arriba", "Défilement haut"),
            PhysicalButton::ScrollDown => self.pick("Scroll Down", "Rolar para Baixo", "Desplazar abajo", "Défilement bas"),
        }
    }

    // =========================================================================
    // Macros Page & Timeline Popup
    // =========================================================================
    pub fn macro_library_group(self) -> &'static str {
        self.pick("Macro Library", "Biblioteca de Macros", "Biblioteca de macros", "Bibliothèque de macros")
    }
    pub fn macro_library_desc(self) -> &'static str {
        self.pick(
            "Create hardware macros, toggle them on/off, and click any macro to edit its timeline",
            "Crie macros, ligue ou desligue na chave lateral e clique em qualquer macro para editar a linha do tempo",
            "Crea macros, actívalas o desactívalas y haz clic en cualquiera para editar su línea de tiempo",
            "Créez des macros, activez-les et cliquez sur une macro pour éditer sa chronologie",
        )
    }
    pub fn new_macro_name(self) -> &'static str {
        self.pick("New Macro Name", "Nome da Nova Macro", "Nombre de la nueva macro", "Nom de la nouvelle macro")
    }
    pub fn add_macro(self) -> &'static str {
        self.pick("Create Macro", "Criar Macro", "Crear macro", "Créer macro")
    }
    pub fn no_macros_saved(self) -> &'static str {
        self.pick("No macros saved", "Nenhuma macro salva", "No hay macros guardadas", "Aucune macro enregistrée")
    }
    pub fn no_macros_sub(self) -> &'static str {
        self.pick(
            "Enter a name above and click 'Create Macro'",
            "Digite um nome acima e clique em 'Criar Macro'",
            "Escribe un nombre arriba y haz clic en 'Crear macro'",
            "Saisissez un nom ci-dessus puis cliquez sur 'Créer macro'",
        )
    }
    pub fn delete_macro_tooltip(self) -> &'static str {
        self.pick("Delete macro", "Excluir macro", "Eliminar macro", "Supprimer la macro")
    }
    pub fn duplicate_action(self) -> &'static str {
        self.pick("Duplicate", "Duplicar", "Duplicar", "Dupliquer")
    }
    pub fn copy_word(self) -> &'static str {
        self.pick("Copy", "Cópia", "Copia", "Copie")
    }
    pub fn delete_action(self) -> &'static str {
        self.pick("Delete", "Excluir", "Eliminar", "Supprimer")
    }
    pub fn toggle_macro_tooltip(self) -> &'static str {
        self.pick(
            "Enable or disable this macro on the mouse",
            "Ligar ou desligar esta macro no mouse",
            "Activar o desactivar esta macro en el ratón",
            "Activer ou désactiver cette macro sur la souris",
        )
    }
    pub fn macro_click_to_edit(self) -> &'static str {
        self.pick(
            "Click to edit timeline",
            "Clique para editar a linha do tempo",
            "Haz clic para editar la línea de tiempo",
            "Cliquez pour éditer la chronologie",
        )
    }
    pub fn macro_row_summary(self, trigger: &str, blocks: usize, events: usize) -> String {
        match self {
            Self::En => format!("{trigger} · {blocks} blocks · {events}/46 steps"),
            Self::Pt => format!("{trigger} · {blocks} blocos · {events}/46 passos"),
            Self::Es => format!("{trigger} · {blocks} bloques · {events}/46 pasos"),
            Self::Fr => format!("{trigger} · {blocks} blocs · {events}/46 étapes"),
        }
    }
    pub fn macro_dialog_subtitle(self, events: usize) -> String {
        match self {
            Self::En => format!("Timeline · {events}/46 hardware steps"),
            Self::Pt => format!("Linha do tempo · {events}/46 passos no mouse"),
            Self::Es => format!("Línea de tiempo · {events}/46 pasos de hardware"),
            Self::Fr => format!("Chronologie · {events}/46 étapes matérielles"),
        }
    }
    pub fn timeline_add_btn(self) -> &'static str {
        self.pick("Add", "Adicionar", "Añadir", "Ajouter")
    }
    pub fn block_delay(self) -> &'static str {
        self.pick("Delay", "Atraso", "Retardo", "Délai")
    }
    pub fn block_trigger_key(self) -> &'static str {
        self.pick("Trigger Key", "Tecla ativadora", "Tecla activadora", "Touche déclencheuse")
    }
    pub fn block_key_to_fire(self) -> &'static str {
        self.pick("Key to Fire", "Tecla a ser disparada", "Tecla a disparar", "Touche à déclencher")
    }
    pub fn block_loop_start(self) -> &'static str {
        self.pick("Loop Start", "Início de loop", "Inicio de bucle", "Début de boucle")
    }
    pub fn block_loop_end(self) -> &'static str {
        self.pick("Loop End", "Final de loop", "Final de bucle", "Fin de boucle")
    }
    pub fn trigger_mandatory_sub(self) -> &'static str {
        self.pick(
            "Mandatory top block · Mouse button that activates this macro",
            "Obrigatório acima de tudo · Botão do mouse que dispara esta macro",
            "Obligatorio arriba · Botón del ratón que activa esta macro",
            "Obligatoire en haut · Bouton de souris qui lance cette macro",
        )
    }
    pub fn trigger_pinned_badge(self) -> &'static str {
        self.pick("Pinned at top", "Fixa no topo", "Fija arriba", "Épinglée en haut")
    }
    pub fn trigger_locked_tooltip(self) -> &'static str {
        self.pick(
            "The Trigger Key block must always stay at the top of the timeline",
            "O bloco Tecla ativadora permanece obrigatoriamente acima de tudo",
            "El bloque Tecla activadora siempre permanece arriba de todo",
            "Le bloc Touche déclencheuse reste obligatoirement tout en haut",
        )
    }
    pub fn key_fire_action_label(self, action: KeyFireAction) -> &'static str {
        match action {
            KeyFireAction::Tap => self.pick("Tap", "Tocar", "Pulsar", "Frapper"),
            KeyFireAction::Down => self.pick("Press", "Pressionar", "Mantener", "Maintenir"),
            KeyFireAction::Up => self.pick("Release", "Soltar", "Soltar", "Relâcher"),
        }
    }
    pub fn repeat_fixed(self) -> &'static str {
        self.pick("Fixed (Nx)", "Fixo (Nx)", "Fijo (Nx)", "Fixe (Nx)")
    }
    pub fn repeat_while_held(self) -> &'static str {
        self.pick("While Held", "Enquanto segurar", "Al mantener", "Tant que maintenu")
    }
    pub fn repeat_toggle(self) -> &'static str {
        self.pick("Toggle On/Off", "Alternar", "Alternar", "Basculer")
    }
    pub fn drag_handle_tooltip(self) -> &'static str {
        self.pick(
            "Drag to reorder block",
            "Arraste para reposicionar o bloco",
            "Arrastra para reordenar el bloque",
            "Glissez pour réorganiser le bloc",
        )
    }
    pub fn remove_block_tooltip(self) -> &'static str {
        self.pick("Remove block", "Remover bloco", "Eliminar bloque", "Supprimer le bloc")
    }
    pub fn timeline_empty_title(self) -> &'static str {
        self.pick("Timeline is empty", "Linha do tempo vazia", "Línea de tiempo vacía", "Chronologie vide")
    }
    pub fn timeline_empty_sub(self) -> &'static str {
        self.pick(
            "Click 'Add' below to insert Delay, Key to Fire, Loop Start, or Loop End blocks",
            "Clique em 'Adicionar' abaixo para inserir Atraso, Tecla a ser disparada ou Loop",
            "Haz clic en 'Añadir' abajo para insertar Retardo, Tecla o Bucle",
            "Cliquez sur 'Ajouter' ci-dessous pour insérer Délai, Touche ou Boucle",
        )
    }
    pub fn warn_unmatched_loop(self) -> &'static str {
        self.pick(
            "Warning: Unmatched Loop Start / Loop End block",
            "Aviso: Há um bloco Início/Final de loop sem par",
            "Aviso: Hay un bloque Inicio/Final de bucle sin pareja",
            "Avertissement : Bloc Début/Fin de boucle non apparié",
        )
    }
    pub fn warn_exceeds_limit(self) -> &'static str {
        self.pick(
            "Warning: Exceeds 46-step hardware limit (extra steps will be truncated)",
            "Aviso: Excede o limite de 46 passos do mouse (passos extras serão cortados)",
            "Aviso: Supera el límite de 46 pasos del ratón (se recortará el exceso)",
            "Avertissement : Dépasse la limite de 46 étapes matérielles",
        )
    }
    pub fn clear_blocks_btn(self) -> &'static str {
        self.pick("Clear Blocks", "Limpar Blocos", "Limpiar bloques", "Effacer les blocs")
    }
    pub fn close_btn(self) -> &'static str {
        self.pick("Done", "Concluir", "Listo", "Terminer")
    }
    pub fn loop_end_sub(self) -> &'static str {
        self.pick(
            "Closes the matching Loop Start block above",
            "Fecha o bloco Início de loop correspondente acima",
            "Cierra el bloque Inicio de bucle correspondiente",
            "Ferme le bloc Début de boucle correspondant",
        )
    }

    // =========================================================================
    // Power Page
    // =========================================================================
    pub fn device_status_group(self) -> &'static str {
        self.pick("Device Status", "Status do Dispositivo", "Estado del dispositivo", "État de l'appareil")
    }
    pub fn device_status_desc(self) -> &'static str {
        self.pick(
            "Live telemetry from HID Input Report 0x03",
            "Telemetria em tempo real via HID Input Report 0x03",
            "Telemetría en vivo mediante HID Input Report 0x03",
            "Télémétrie en direct via HID Input Report 0x03",
        )
    }
    pub fn connection_title(self) -> &'static str {
        self.pick("Connection", "Conexão", "Conexión", "Connexion")
    }
    pub fn battery_level_title(self) -> &'static str {
        self.pick("Battery Level", "Nível de Bateria", "Nivel de batería", "Niveau de batterie")
    }
    pub fn disconnected_detail(self) -> &'static str {
        self.pick(
            "Disconnected — plug in USB-C or 2.4 GHz dongle",
            "Desconectado — conecte o cabo USB-C ou dongle 2.4 GHz",
            "Desconectado — conecta el cable USB-C o el dongle 2.4 GHz",
            "Déconnecté — branchez le câble USB-C ou le dongle 2.4 GHz",
        )
    }
    pub fn unavailable(self) -> &'static str {
        self.pick("Unavailable", "Indisponível", "No disponible", "Indisponible")
    }
    pub fn charging_usb(self) -> &'static str {
        self.pick("Charging / USB Powered", "Carregando / Alimentado via USB", "Cargando / Alimentación USB", "En charge / Alimenté par USB")
    }
    pub fn waiting_heartbeat(self) -> &'static str {
        self.pick(
            "Waiting for 2.4 GHz heartbeat (move mouse)...",
            "Aguardando sinal 2.4 GHz (mova o mouse)...",
            "Esperando señal 2.4 GHz (mueve el ratón)...",
            "En attente du signal 2.4 GHz (bougez la souris)...",
        )
    }
    pub fn power_mgmt_group(self) -> &'static str {
        self.pick("Power Management", "Gerenciamento de Energia", "Gestión de energía", "Gestion de l'alimentation")
    }
    pub fn power_mgmt_desc(self) -> &'static str {
        self.pick(
            "Configure idle sleep and deep sleep timers for 2.4 GHz wireless mode",
            "Configure o tempo de repouso e suspensão profunda no modo 2.4 GHz",
            "Configura los tiempos de reposo y suspensión profunda en 2.4 GHz",
            "Configurez la mise en veille et la veille profonde en 2.4 GHz",
        )
    }
    pub fn sleep_timer_title(self) -> &'static str {
        self.pick("Sleep Timer (minutes)", "Tempo para Repouso (minutos)", "Tiempo de reposo (minutos)", "Délai de veille (minutes)")
    }
    pub fn sleep_timer_sub(self) -> &'static str {
        self.pick(
            "0.5 to 30.0 minutes before entering light sleep",
            "0,5 a 30,0 minutos antes de entrar em repouso leve",
            "0,5 a 30,0 minutos antes de entrar en reposo ligero",
            "0,5 à 30,0 minutes avant la mise en veille légère",
        )
    }
    pub fn deep_sleep_title(self) -> &'static str {
        self.pick("Deep Sleep Timer (minutes)", "Suspensão Profunda (minutos)", "Suspensión profunda (minutos)", "Veille profonde (minutes)")
    }
    pub fn deep_sleep_sub(self) -> &'static str {
        self.pick(
            "1 to 60 minutes before entering deep power-saving sleep",
            "1 a 60 minutos antes de entrar em economia profunda",
            "1 a 60 minutos antes de entrar en ahorro profundo",
            "1 à 60 minutes avant la veille profonde",
        )
    }

    // =========================================================================
    // Settings & About Page
    // =========================================================================
    pub fn app_settings_group(self) -> &'static str {
        self.pick("Application", "Aplicativo", "Aplicación", "Application")
    }
    pub fn app_settings_desc(self) -> &'static str {
        self.pick(
            "Configure tray behavior, language, and interface appearance",
            "Configure o comportamento no tray, idioma e aparência",
            "Configura la bandeja del sistema, idioma y apariencia",
            "Configurez la barre système, la langue et l'apparence",
        )
    }
    pub fn persist_tray_title(self) -> &'static str {
        self.pick("Persist in System Tray", "Manter na Bandeja (Tray)", "Mantener en la bandeja (Tray)", "Rester dans la barre système")
    }
    pub fn persist_tray_sub(self) -> &'static str {
        self.pick(
            "Minimize to the system tray with live battery tooltip when closing the window",
            "Minimizar para o tray com indicador de bateria ao fechar a janela",
            "Minimizar a la bandeja con estado de batería al cerrar la ventana",
            "Réduire dans la barre système avec l'état de batterie à la fermeture",
        )
    }
    pub fn theme_title(self) -> &'static str {
        self.pick("Theme", "Tema", "Tema", "Thème")
    }
    pub fn theme_sub(self) -> &'static str {
        self.pick(
            "Choose between Light, Dark, or follow the desktop color scheme",
            "Escolha entre Claro, Escuro ou seguir o tema do sistema",
            "Elige entre Claro, Oscuro o seguir el tema del sistema",
            "Choisissez Clair, Sombre ou suivre le thème du système",
        )
    }
    pub fn theme_system(self) -> &'static str {
        self.pick("Follow System", "Seguir Sistema", "Seguir sistema", "Suivre le système")
    }
    pub fn theme_light(self) -> &'static str {
        self.pick("Light", "Claro", "Claro", "Clair")
    }
    pub fn theme_dark(self) -> &'static str {
        self.pick("Dark", "Escuro", "Oscuro", "Sombre")
    }
    pub fn language_title(self) -> &'static str {
        self.pick("Language", "Idioma", "Idioma", "Langue")
    }
    pub fn language_sub(self) -> &'static str {
        self.pick(
            "Interface display language",
            "Idioma da interface do aplicativo",
            "Idioma de la interfaz de la aplicación",
            "Langue d'affichage de l'interface",
        )
    }
    pub fn backup_group(self) -> &'static str {
        self.pick("Backup & Restore", "Backup e Restauração", "Copia de seguridad", "Sauvegarde et restauration")
    }
    pub fn backup_desc(self) -> &'static str {
        self.pick(
            "Export all profiles, macros, and settings to a readable JSON file or import a saved backup",
            "Exporte perfis, macros e opções em um arquivo JSON legível ou importe um backup salvo",
            "Exporta perfiles, macros y ajustes a un archivo JSON legible o importa una copia guardada",
            "Exportez vos profils, macros et paramètres en JSON lisible ou importez une sauvegarde",
        )
    }
    pub fn export_config_title(self) -> &'static str {
        self.pick("Export Configuration", "Exportar Configurações", "Exportar configuración", "Exporter la configuration")
    }
    pub fn export_config_sub(self) -> &'static str {
        self.pick(
            "Save a human-readable JSON backup file",
            "Salvar um arquivo JSON legível para backup",
            "Guardar un archivo JSON legible de respaldo",
            "Enregistrer un fichier JSON lisible de sauvegarde",
        )
    }
    pub fn export_btn(self) -> &'static str {
        self.pick("Export JSON", "Exportar JSON", "Exportar JSON", "Exporter JSON")
    }
    pub fn import_config_title(self) -> &'static str {
        self.pick("Import Configuration", "Importar Configurações", "Importar configuración", "Importer la configuration")
    }
    pub fn import_config_sub(self) -> &'static str {
        self.pick(
            "Load profiles, macros, and settings from a JSON backup file",
            "Carregar perfis, macros e opções de um arquivo JSON de backup",
            "Cargar perfiles, macros y ajustes desde un archivo JSON",
            "Charger les profils, macros et paramètres depuis un fichier JSON",
        )
    }
    pub fn import_btn(self) -> &'static str {
        self.pick("Import JSON", "Importar JSON", "Importar JSON", "Importer JSON")
    }
    pub fn dialog_export_title(self) -> &'static str {
        self.pick("Export Configuration Backup", "Exportar Backup de Configurações", "Exportar copia de seguridad", "Exporter la sauvegarde")
    }
    pub fn dialog_import_title(self) -> &'static str {
        self.pick("Import Configuration Backup", "Importar Backup de Configurações", "Importar copia de seguridad", "Importer la sauvegarde")
    }
    pub fn json_filter_name(self) -> &'static str {
        self.pick("JSON files (*.json)", "Arquivos JSON (*.json)", "Archivos JSON (*.json)", "Fichiers JSON (*.json)")
    }
    pub fn toast_exported(self) -> &'static str {
        self.pick(
            "Configuration exported successfully",
            "Configurações exportadas com sucesso",
            "Configuración exportada con éxito",
            "Configuration exportée avec succès",
        )
    }
    pub fn toast_imported(self) -> &'static str {
        self.pick(
            "Configuration imported — click Apply to sync to mouse",
            "Configurações importadas — clique em Aplicar para gravar no mouse",
            "Configuración importada — haz clic en Aplicar para sincronizar",
            "Configuration importée — cliquez sur Appliquer pour synchroniser",
        )
    }
    pub fn toast_export_failed(self) -> &'static str {
        self.pick("Failed to export JSON:", "Falha ao exportar JSON:", "Error al exportar JSON:", "Échec de l'export JSON :")
    }
    pub fn toast_import_failed(self) -> &'static str {
        self.pick("Invalid or unreadable JSON file:", "Arquivo JSON inválido ou ilegível:", "Archivo JSON no válido o ilegible:", "Fichier JSON invalide ou illisible :")
    }
    pub fn about_group(self) -> &'static str {
        self.pick("About", "Sobre", "Acerca de", "À propos")
    }
    pub fn version_label(self, v: &str) -> String {
        match self {
            Self::En => format!("Version {v}"),
            Self::Pt => format!("Versão {v}"),
            Self::Es => format!("Versión {v}"),
            Self::Fr => format!("Version {v}"),
        }
    }
    pub fn author_title(self) -> &'static str {
        self.pick("Author (GitHub)", "Autor (GitHub)", "Autor (GitHub)", "Auteur (GitHub)")
    }
    pub fn repository_title(self) -> &'static str {
        self.pick("Repository", "Repositório", "Repositorio", "Dépôt")
    }
    pub fn open_github(self) -> &'static str {
        self.pick("Open on GitHub", "Abrir no GitHub", "Abrir en GitHub", "Ouvrir sur GitHub")
    }
    pub fn license_title(self) -> &'static str {
        self.pick("License", "Licença", "Licencia", "Licence")
    }
    pub fn disclaimer_text(self) -> &'static str {
        self.pick(
            "Disclaimer: This is an independent, community-developed open-source project. \
             It is not affiliated with, endorsed by, or related to Attack Shark or its parent company.",
            "Aviso: Este é um projeto open-source independente desenvolvido pela comunidade. \
             Este software não possui relação, afiliação ou vínculo com a Attack Shark ou a empresa dona da marca.",
            "Aviso: Este es un proyecto de código abierto independiente desarrollado por la comunidad. \
             No está afiliado, respaldado ni relacionado con Attack Shark ni su empresa matriz.",
            "Avertissement : Ce logiciel est un projet open-source indépendant développé par la communauté. \
             Il n'est ni affilié, ni approuvé, ni lié à Attack Shark ou à sa société mère.",
        )
    }
}
