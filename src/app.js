// Tauri API imports
const { invoke } = window.__TAURI__.tauri;
const { emit, listen } = window.__TAURI__.event;
const { message, ask, open } = window.__TAURI__.dialog;

// Application state
let currentSession = null;
let sessions = [];
let workflows = [];
let config = {};

// DOM elements
const elements = {
    aiInput: document.getElementById('ai-input'),
    directInput: document.getElementById('direct-input'),
    generateBtn: document.getElementById('generate-btn'),
    executeBtn: document.getElementById('execute-btn'),
    commandBlocks: document.getElementById('command-blocks'),
    sessionsList: document.getElementById('sessions-list'),
    workflowsList: document.getElementById('workflows-list'),
    newSessionBtn: document.getElementById('new-session-btn'),
    workflowsBtn: document.getElementById('workflows-btn'),
    settingsBtn: document.getElementById('settings-btn'),
    
    // Modals
    confirmationModal: document.getElementById('confirmation-modal'),
    settingsModal: document.getElementById('settings-modal'),
    dangerousCommand: document.getElementById('dangerous-command'),
    confirmCancel: document.getElementById('confirm-cancel'),
    confirmExecute: document.getElementById('confirm-execute'),
    settingsForm: document.getElementById('settings-form'),
    settingsCancel: document.getElementById('settings-cancel'),
    settingsSave: document.getElementById('settings-save')
};

// Initialize the application
document.addEventListener('DOMContentLoaded', async () => {
    setupEventListeners();
    await loadConfig();
    await loadSessions();
    await loadWorkflows();
    
    // Create a default session if none exist
    if (sessions.length === 0) {
        await createNewSession();
    }
    
    console.log('Sulphur AI initialized successfully');
});

// Event listeners setup
function setupEventListeners() {
    // AI command generation
    elements.generateBtn.addEventListener('click', handleGenerateCommand);
    elements.aiInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') handleGenerateCommand();
    });

    // Direct command execution
    elements.executeBtn.addEventListener('click', handleDirectExecute);
    elements.directInput.addEventListener('keypress', (e) => {
        if (e.key === 'Enter') handleDirectExecute();
    });

    // Header buttons
    elements.newSessionBtn.addEventListener('click', createNewSession);
    elements.workflowsBtn.addEventListener('click', showWorkflows);
    elements.settingsBtn.addEventListener('click', showSettings);

    // Modal controls
    elements.confirmCancel.addEventListener('click', hideConfirmationModal);
    elements.confirmExecute.addEventListener('click', confirmDangerousExecution);
    elements.settingsCancel.addEventListener('click', hideSettingsModal);
    elements.settingsSave.addEventListener('click', saveSettings);

    // Close modals when clicking outside
    elements.confirmationModal.addEventListener('click', (e) => {
        if (e.target === elements.confirmationModal) hideConfirmationModal();
    });
    elements.settingsModal.addEventListener('click', (e) => {
        if (e.target === elements.settingsModal) hideSettingsModal();
    });

    // Close modals with X button
    document.querySelectorAll('.modal-close').forEach(btn => {
        btn.addEventListener('click', (e) => {
            const modal = e.target.closest('.modal');
            modal.classList.remove('active');
        });
    });
}

// Load application configuration
async function loadConfig() {
    try {
        config = await invoke('get_config');
        updateUIFromConfig();
    } catch (error) {
        console.error('Failed to load config:', error);
        showErrorMessage('Failed to load configuration');
    }
}

// Update UI elements based on configuration
function updateUIFromConfig() {
    // Apply theme
    document.body.className = `theme-${config.ui.theme}`;
    
    // Update settings form
    if (elements.settingsForm) {
        document.getElementById('ai-provider').value = config.ai.provider;
        document.getElementById('ai-model').value = config.ai.model;
        document.getElementById('theme').value = config.ui.theme;
        // Don't populate API key for security
    }
}

// Load sessions from backend
async function loadSessions() {
    try {
        sessions = await invoke('get_sessions');
        renderSessions();
    } catch (error) {
        console.error('Failed to load sessions:', error);
        sessions = [];
    }
}

// Load workflows from backend
async function loadWorkflows() {
    try {
        workflows = await invoke('get_workflows');
        renderWorkflows();
    } catch (error) {
        console.error('Failed to load workflows:', error);
        workflows = [];
    }
}

// Create a new session
async function createNewSession() {
    try {
        const sessionName = `Session ${sessions.length + 1}`;
        const sessionId = await invoke('create_session', { name: sessionName });
        
        await loadSessions();
        setCurrentSession(sessionId);
    } catch (error) {
        console.error('Failed to create session:', error);
        showErrorMessage('Failed to create new session');
    }
}

// Set the current active session
function setCurrentSession(sessionId) {
    currentSession = sessionId;
    
    // Update UI to show active session
    document.querySelectorAll('.session-item').forEach(item => {
        item.classList.toggle('active', item.dataset.sessionId === sessionId);
    });
    
    // Clear command blocks and load session data
    elements.commandBlocks.innerHTML = '';
    
    // In a real implementation, you'd load the session's command blocks
}

// Render sessions in the sidebar
function renderSessions() {
    elements.sessionsList.innerHTML = '';
    
    sessions.forEach(session => {
        const sessionItem = document.createElement('div');
        sessionItem.className = 'session-item';
        sessionItem.dataset.sessionId = session.id;
        sessionItem.textContent = session.name;
        sessionItem.addEventListener('click', () => setCurrentSession(session.id));
        
        if (session.id === currentSession) {
            sessionItem.classList.add('active');
        }
        
        elements.sessionsList.appendChild(sessionItem);
    });
}

// Render workflows in the sidebar
function renderWorkflows() {
    elements.workflowsList.innerHTML = '';
    
    workflows.forEach(workflow => {
        const workflowItem = document.createElement('div');
        workflowItem.className = 'workflow-item';
        workflowItem.dataset.workflowId = workflow.id;
        workflowItem.textContent = workflow.name;
        workflowItem.title = workflow.description;
        workflowItem.addEventListener('click', () => executeWorkflow(workflow.id));
        
        elements.workflowsList.appendChild(workflowItem);
    });
}

// Handle AI command generation
async function handleGenerateCommand() {
    const prompt = elements.aiInput.value.trim();
    if (!prompt) return;
    
    try {
        setLoading(elements.generateBtn, true);
        
        const response = await invoke('ai_generate_command', {
            request: {
                prompt: prompt,
                context: null
            }
        });
        
        elements.aiInput.value = '';
        elements.directInput.value = response.command;
        elements.directInput.focus();
        
        if (response.is_dangerous) {
            showConfirmationModal(response.command);
        }
        
    } catch (error) {
        console.error('Failed to generate command:', error);
        showErrorMessage(`Failed to generate command: ${error}`);
    } finally {
        setLoading(elements.generateBtn, false);
    }
}

// Handle direct command execution
async function handleDirectExecute() {
    const command = elements.directInput.value.trim();
    if (!command) return;
    
    await executeCommand(command, false);
}

// Execute a command
async function executeCommand(command, confirmed = false) {
    try {
        setLoading(elements.executeBtn, true);
        
        const response = await invoke('execute_command', {
            request: {
                command: command,
                session_id: currentSession,
                confirmed: confirmed
            }
        });
        
        elements.directInput.value = '';
        addCommandBlock(command, response);
        
    } catch (error) {
        console.error('Command execution failed:', error);
        
        if (error.includes('requires confirmation')) {
            showConfirmationModal(command);
        } else {
            addCommandBlock(command, {
                success: false,
                stdout: '',
                stderr: error,
                exit_code: -1,
                execution_time_ms: 0
            });
            showErrorMessage(`Command failed: ${error}`);
        }
    } finally {
        setLoading(elements.executeBtn, false);
    }
}

// Add a command block to the UI
function addCommandBlock(command, result) {
    const blockElement = document.createElement('div');
    blockElement.className = 'command-block';
    
    const statusClass = result.success ? 'success' : 'error';
    const statusText = result.success ? 'Success' : `Error (${result.exit_code})`;
    
    blockElement.innerHTML = `
        <div class="command-header">
            <span class="command-text">${escapeHtml(command)}</span>
            <div class="command-status">
                <span class="status-dot ${statusClass}"></span>
                <span>${statusText}</span>
                <span class="text-muted">${result.execution_time_ms}ms</span>
            </div>
        </div>
        <div class="command-output">
            ${result.stdout ? `<div class="output-stdout">${escapeHtml(result.stdout)}</div>` : ''}
            ${result.stderr ? `<div class="output-stderr">${escapeHtml(result.stderr)}</div>` : ''}
        </div>
    `;
    
    elements.commandBlocks.appendChild(blockElement);
    blockElement.scrollIntoView({ behavior: 'smooth' });
}

// Show confirmation modal for dangerous commands
function showConfirmationModal(command) {
    elements.dangerousCommand.textContent = command;
    elements.confirmationModal.classList.add('active');
    
    // Store the command for later execution
    elements.confirmExecute.dataset.command = command;
}

// Hide confirmation modal
function hideConfirmationModal() {
    elements.confirmationModal.classList.remove('active');
    delete elements.confirmExecute.dataset.command;
}

// Confirm execution of dangerous command
async function confirmDangerousExecution() {
    const command = elements.confirmExecute.dataset.command;
    if (!command) return;
    
    hideConfirmationModal();
    await executeCommand(command, true);
}

// Show settings modal
function showSettings() {
    elements.settingsModal.classList.add('active');
}

// Hide settings modal
function hideSettingsModal() {
    elements.settingsModal.classList.remove('active');
}

// Save settings
async function saveSettings() {
    try {
        const newConfig = {
            ...config,
            ai: {
                ...config.ai,
                provider: document.getElementById('ai-provider').value,
                model: document.getElementById('ai-model').value
            },
            ui: {
                ...config.ui,
                theme: document.getElementById('theme').value
            }
        };
        
        const apiKey = document.getElementById('api-key').value;
        if (apiKey) {
            newConfig.ai.api_key = apiKey;
        }
        
        await invoke('update_config', { newConfig });
        config = newConfig;
        updateUIFromConfig();
        hideSettingsModal();
        
        showSuccessMessage('Settings saved successfully');
    } catch (error) {
        console.error('Failed to save settings:', error);
        showErrorMessage('Failed to save settings');
    }
}

// Execute a workflow
async function executeWorkflow(workflowId) {
    try {
        const result = await invoke('execute_workflow', {
            request: {
                workflow_id: workflowId,
                variables: {}
            }
        });
        
        showSuccessMessage('Workflow executed successfully');
        // Reload sessions to show updated command history
        await loadSessions();
        
    } catch (error) {
        console.error('Workflow execution failed:', error);
        showErrorMessage(`Workflow failed: ${error}`);
    }
}

// Show workflows (placeholder for future workflow management UI)
function showWorkflows() {
    showInfoMessage('Workflow management UI coming soon!');
}

// Utility functions
function setLoading(button, loading) {
    if (loading) {
        button.disabled = true;
        button.innerHTML = '<div class="spinner"></div>';
    } else {
        button.disabled = false;
        // Restore original button content
        if (button === elements.generateBtn) {
            button.innerHTML = '<svg class="icon" fill="currentColor" viewBox="0 0 24 24"><path d="M2,21L23,12L2,3V10L17,12L2,14V21Z"/></svg>';
        } else if (button === elements.executeBtn) {
            button.innerHTML = '<svg class="icon" fill="currentColor" viewBox="0 0 24 24"><path d="M8,5.14V19.14L19,12.14L8,5.14Z"/></svg>';
        }
    }
}

function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

function showErrorMessage(message) {
    console.error(message);
    // In a real app, you might show a toast notification
    alert(`Error: ${message}`);
}

function showSuccessMessage(message) {
    console.log(message);
    // In a real app, you might show a toast notification
    alert(`Success: ${message}`);
}

function showInfoMessage(message) {
    console.info(message);
    // In a real app, you might show a toast notification
    alert(`Info: ${message}`);
}

// Export for potential testing or external usage
window.SulphurAI = {
    loadConfig,
    loadSessions,
    loadWorkflows,
    executeCommand,
    showSettings
};
