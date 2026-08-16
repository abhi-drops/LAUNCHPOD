import { openUrl } from "@tauri-apps/plugin-opener";
import rocketLogo from "../assets/rocket.png";

type Props = {
  onClose: () => void;
};

const EMAIL = "abhinand4work@gmail.com";
const LINKEDIN_URL = "https://www.linkedin.com/in/abhinand-a-s-";

function AboutModal({ onClose }: Props) {
  return (
    <div className="modal-backdrop">
      <div className="modal about-modal">
        <header className="modal-topbar">
          <div className="about-brand">
            <img src={rocketLogo} alt="" className="about-brand-logo" />
            <h2 className="about-brand-title">LAUNCHPOD</h2>
          </div>
          <button type="button" className="modal-close" onClick={onClose} aria-label="Close">
            ✕
          </button>
        </header>

        <div className="about-body">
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
