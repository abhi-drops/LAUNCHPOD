import { openUrl } from "@tauri-apps/plugin-opener";
import { getIcon } from "../lib/icons";

type Props = {
  onClose: () => void;
};

const EMAIL = "abhinand4work@gmail.com";
const LINKEDIN_URL = "https://www.linkedin.com/in/abhinand-a-s-";

function AboutModal({ onClose }: Props) {
  const Icon = getIcon("Rocket");

  return (
    <div className="modal-backdrop">
      <div className="modal about-modal">
        <header className="modal-topbar">
          <h2>About</h2>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="about-body">
          <div className="about-avatar">{Icon && <Icon size={40} primaryColor="#3FA34D" />}</div>
          <p className="about-name">Abhinand A S</p>
          <p className="about-role">Web fullstack developer</p>

          <div className="about-contacts">
            <button
              type="button"
              className="about-contact-row"
              onClick={() => openUrl(`mailto:${EMAIL}`)}
            >
              <span className="about-contact-icon">✉</span>
              <span>{EMAIL}</span>
            </button>
            <button
              type="button"
              className="about-contact-row"
              onClick={() => openUrl(LINKEDIN_URL)}
            >
              <span className="about-contact-icon">in</span>
              <span>linkedin.com/in/abhinand-a-s-</span>
            </button>
          </div>
        </div>

        <footer className="modal-actions">
          <button type="button" className="btn-primary" onClick={onClose}>
            Close
          </button>
        </footer>
      </div>
    </div>
  );
}

export default AboutModal;
